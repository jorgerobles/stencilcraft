use crate::StencilApp;
use crate::bulk::BulkKind;
use crate::rows::{
    EYE_COLUMN, Highlight, LINK_COLUMN, MembersDrag, NAME_COLUMN, OpKey, OpRowInfo, OpSource,
    RowVisual, ShapesDrag, operation_icon,
};
use craft_behavior::{EditEvent, IconId, Selection};
use craft_theme::{ControlSize, Srgba};
use craft_ui::buttons::IconButton;
use craft_ui::choice::Swatch;
use craft_ui::contract::{
    Bind, CollectionEvent, ColumnSpec, Entry, Props as _, Show as _, ShowCollection as _,
    ShowContainer as _, ToggleColumn, Trigger,
};
use craft_ui::list::{List, ListRow, RowEvent, RowInk, ToggleCell, ToggleFace, ToggleState};
use craft_ui::menu::{Menu, MenuItem};
use craft_ui::primitives::IconSpec;
use craft_ui::sections::{Panel, Section};
use eframe::egui;
use stencilcraft_engine::Command;
use stencilcraft_engine::document::DocumentCommand;

impl StencilApp {
    /// The Layers workspace panel: geometry as geometry (groups + shapes) and
    /// operations as operations (`Document.operations`), side by side.
    pub fn layers_panel(&mut self, ui: &mut egui::Ui) {
        self.geometry_panel(ui);
        self.operations_panel(ui);
    }

    /// Overlays anchored to widgets inside the dock panels. Rendered once
    /// after the dock so split Geometry/Operations panels keep their popups.
    pub fn operation_overlays(&mut self, ui: &mut egui::Ui) {
        self.bulk_confirm_dialog(ui);
        self.assign_operation_dialog(ui);
        self.tag_overflow_popup(ui);
        self.operation_settings_popup(ui);
        self.operation_rename_popup(ui);
        self.operation_color_popup(ui);
        self.profile_color_popup(ui);
        self.profile_link_confirm_dialog(ui);
        self.profile_settings_popup(ui);
    }

    /// The Operations panel: `Document.operations` with icon, derived pass
    /// number, colour swatch, baked profile and member count. The eye is the
    /// document's visibility.
    pub fn operations_panel(&mut self, ui: &mut egui::Ui) {
        use stencilcraft_ui_egui::layers;

        /// A right-click row action, deferred until the panel closures return.
        #[derive(Clone, Copy)]
        enum OpAct {
            Rename,
            Settings,
            Kind(stencilcraft_doc::OperationKind),
            Up,
            Down,
            Delete,
        }
        let list_id = ui.make_persistent_id("operations-list");
        let mut events: Vec<CollectionEvent<OpKey, RowEvent>> = Vec::new();
        let swatch_click: std::cell::RefCell<Option<(u64, egui::Response)>> =
            std::cell::RefCell::new(None);
        let rename_f2: std::cell::RefCell<Option<(usize, egui::Response)>> =
            std::cell::RefCell::new(None);
        let rename_click: std::cell::RefCell<Option<(u64, egui::Response)>> =
            std::cell::RefCell::new(None);
        let settings_click: std::cell::RefCell<Option<(u64, egui::Response)>> =
            std::cell::RefCell::new(None);
        let delete_click: std::cell::RefCell<Option<u64>> = std::cell::RefCell::new(None);
        let row_action: std::cell::RefCell<Option<(u64, usize, OpAct, egui::Response)>> =
            std::cell::RefCell::new(None);
        let member_remove: std::cell::RefCell<Option<(u64, u64)>> = std::cell::RefCell::new(None);
        let mut bulk: Option<BulkKind> = None;
        let mut add_to_current = false;

        let doc = &self.engine.doc;
        let op_count = doc.operations.len();
        let mut op_rows: Vec<OpRowInfo> = Vec::with_capacity(op_count);
        let mut visuals: Vec<(OpKey, RowVisual)> = Vec::with_capacity(op_count);
        for (index, op) in doc.operations.iter().enumerate() {
            let key = OpKey::Op(index);
            let open = self.open_ops.contains(&op.id);
            op_rows.push(OpRowInfo {
                key,
                depth: 0,
                has_children: !op.members.is_empty(),
                open,
                linked: crate::operations::operation_profile(
                    op,
                    &self.prefs.profiles,
                    &self.detached_ops,
                )
                .is_some(),
            });
            let mut detail = op.kind_name().to_string();
            if let Some(n) = layers::pass_number(doc, index) {
                detail = format!("Pass {n} · {detail}");
            }
            let profile =
                crate::operations::operation_profile(op, &self.prefs.profiles, &self.detached_ops);
            detail = format!(
                "{detail} · {} members · {}% @ {} mm/min · Profile {}",
                op.members.len(),
                op.settings.power,
                op.settings.speed_mm_per_min,
                profile.unwrap_or("none")
            );
            // The colour the canvas paints this operation's shapes in.
            let swatch = self.operation_colour(op);
            visuals.push((
                key,
                RowVisual {
                    label: op.name.clone(),
                    detail,
                    icon: Some(operation_icon(op)),
                    swatch: Some(swatch),
                    dimmed: !op.visible,
                },
            ));
            if open {
                for &shape in &op.members {
                    let member = OpKey::Member { op: op.id, shape };
                    op_rows.push(OpRowInfo {
                        key: member,
                        depth: 1,
                        has_children: false,
                        open: false,
                        linked: false,
                    });
                    visuals.push((
                        member,
                        RowVisual {
                            label: format!("#{shape} · {}", op.name),
                            detail: String::new(),
                            icon: Some(IconId::new("spline")),
                            swatch: None,
                            dimmed: false,
                        },
                    ));
                }
            }
        }
        let mut selection = std::mem::take(&mut self.op_selection);
        let source = OpSource {
            rows: &op_rows,
            doc,
        };

        Panel::new("Operations")
            .footer(|ui, _| {
                ui.horizontal(|ui| {
                    // A new operation over the selection; the chevron lists the variants.
                    if IconButton::new(IconId::new("new_layer"))
                        .label("New operation from all selected")
                        .size(ControlSize::Sm)
                        .show(ui)
                        .response
                        .clicked()
                    {
                        bulk = Some(BulkKind::AllSelected);
                    }
                    let more = IconButton::new(IconId::new("chevron_down"))
                        .label("More new operation actions")
                        .size(ControlSize::Sm)
                        .show(ui)
                        .response;
                    let entries = [
                        Entry::new("each", "New operation: each selected"),
                        Entry::new("all", "New operation: all selected"),
                        Entry::new("current", "All selected to current operation"),
                    ];
                    if let Some(kind) = Menu::new("More new operation actions")
                        .opened_by(&more, Trigger::Press)
                        .pick(ui, &entries)
                        .picked
                    {
                        match kind {
                            "each" => bulk = Some(BulkKind::EachSelected),
                            "all" => bulk = Some(BulkKind::AllSelected),
                            "current" => add_to_current = true,
                            _ => {}
                        }
                    }
                    // Attach the selection to the operation already chosen.
                    if IconButton::new(IconId::new("link_layers"))
                        .label("Add selected to current operation")
                        .size(ControlSize::Sm)
                        .show(ui)
                        .response
                        .on_hover_text("Add the selected shapes to the current operation")
                        .clicked()
                    {
                        add_to_current = true;
                    }
                });
            })
            .show(ui, |ui, _| {
                let _ = Section::fixed("Operations")
                    .id_salt("operations-list-header")
                    .show(ui, |ui, _| {
                        let onto_operation = |at: &craft_ui::contract::DropAt<OpKey>| {
                            matches!(at.key(), Some(OpKey::Op(_)))
                        };
                        let out = List::new("Operations")
                            .id(list_id)
                            .tree(true)
                            // A member row drags onto another operation; shape rows from
                            // Geometry drop onto an operation to join it.
                            .drag_payload(|drag: &craft_ui::contract::ListDrag<OpKey>| {
                                let members: Vec<(u64, u64)> = drag
                                    .keys
                                    .iter()
                                    .filter_map(|key| match key {
                                        OpKey::Member { op, shape } => Some((*op, *shape)),
                                        OpKey::Op(_) => None,
                                    })
                                    .collect();
                                let grabbed = match drag.grabbed {
                                    OpKey::Member { op, shape } => Some((op, shape)),
                                    OpKey::Op(_) => None,
                                };
                                (!members.is_empty()).then_some(MembersDrag { members, grabbed })
                            })
                            .takes_drop(craft_ui::contract::DropKind::new::<ShapesDrag>(
                                craft_ui::contract::DropPlace::Onto,
                                move |_, at| onto_operation(at),
                            ))
                            .takes_drop(craft_ui::contract::DropKind::new::<MembersDrag>(
                                craft_ui::contract::DropPlace::Onto,
                                move |_, at| onto_operation(at),
                            ))
                            .natural_height(true)
                            .header(false)
                            .selection(Bind::bound(&mut selection))
                            .columns(vec![
                                ColumnSpec::toggle(
                                    EYE_COLUMN,
                                    "Visibility",
                                    ToggleColumn::default(),
                                ),
                                ColumnSpec::toggle(LINK_COLUMN, "Link", ToggleColumn::default()),
                                ColumnSpec::new(
                                    NAME_COLUMN,
                                    "Name",
                                    craft_behavior::ColumnWidth::fill(1.0),
                                ),
                            ])
                            .show_items(ui, &source, &mut |key, icx| {
                                let visual =
                                    visuals.iter().find(|(k, _)| *k == *key).map(|(_, v)| v);
                                let (eye, linked, link_name) = match *key {
                                    OpKey::Op(index) => doc
                                        .operations
                                        .get(index)
                                        .map(|op| {
                                            let profile = crate::operations::operation_profile(
                                                op,
                                                &self.prefs.profiles,
                                                &self.detached_ops,
                                            );
                                            (
                                                op.visible,
                                                profile.is_some(),
                                                match profile {
                                                    Some(name) => {
                                                        format!("Unlink Profile {name}")
                                                    }
                                                    None => format!(
                                                        "Link Profile {}",
                                                        crate::operations::matching_profile(
                                                            op,
                                                            &self.prefs.profiles
                                                        )
                                                        .map_or(op.name.as_str(), |profile| {
                                                            profile.name.as_str()
                                                        })
                                                    ),
                                                },
                                            )
                                        })
                                        .unwrap_or_default(),
                                    OpKey::Member { .. } => (false, false, String::new()),
                                };
                                let mut row = ListRow::new(
                                    visual.map(|v| v.label.clone()).unwrap_or_default(),
                                )
                                .cells(icx.cells())
                                .depth(usize::from(matches!(*key, OpKey::Member { .. })));
                                // Only operations carry the enable (eye) and link toggles;
                                // a member row is the shape and its remove button.
                                if matches!(*key, OpKey::Op(_)) {
                                    row = row.toggle(ToggleCell::eye(EYE_COLUMN, eye)).toggle(
                                        ToggleCell::new(
                                            LINK_COLUMN,
                                            ToggleFace::icons(
                                                IconId::new("link"),
                                                IconId::new("unlink"),
                                            ),
                                            ToggleState::of(linked),
                                            link_name,
                                        )
                                        .always_visible(),
                                    );
                                }
                                if let OpKey::Op(index) = *key
                                    && let Some(op) = doc.operations.get(index)
                                    && !op.members.is_empty()
                                {
                                    row = row.group(self.open_ops.contains(&op.id));
                                }
                                if let Some(v) = visual {
                                    if !v.detail.is_empty() {
                                        row = row.detail(v.detail.clone());
                                    }
                                    if let Some(icon) = &v.icon {
                                        row = row.icon(IconSpec::svg(icon.clone()));
                                    }
                                    // Colour swatch: opens the colour picker for this operation.
                                    if let (Some(col), OpKey::Op(index)) = (v.swatch, *key)
                                        && let Some(op) = doc.operations.get(index)
                                    {
                                        let hit = &swatch_click;
                                        let name = op.name.clone();
                                        let id = op.id;
                                        row = row.trailing_field(
                                            Swatch::new(format!("Colour {name}"), Srgba::from(col)),
                                            move |out| {
                                                if out.response.clicked() {
                                                    *hit.borrow_mut() = Some((id, out.response));
                                                }
                                            },
                                        );
                                    }
                                    // Settings gear, delete and the actions menu, as in
                                    // the former UI.
                                    if let OpKey::Op(index) = *key
                                        && let Some(op) = doc.operations.get(index)
                                    {
                                        let id = op.id;
                                        let settings_hit = &settings_click;
                                        let delete_hit = &delete_click;
                                        let label = v.label.clone();
                                        row = row.trailing_field(
                                            IconButton::new(IconId::new("settings"))
                                                .label(format!("Operation settings {label}"))
                                                .size(ControlSize::Sm),
                                            move |out| {
                                                if out.response.clicked() {
                                                    *settings_hit.borrow_mut() =
                                                        Some((id, out.response));
                                                }
                                            },
                                        );
                                        row = row.trailing_field(
                                            IconButton::new(IconId::new("trash"))
                                                .label(format!("Delete operation {label}"))
                                                .size(ControlSize::Sm),
                                            move |out| {
                                                if out.response.clicked() {
                                                    *delete_hit.borrow_mut() = Some(id);
                                                }
                                            },
                                        );
                                        let rename_hit = &rename_click;
                                        row = row.trailing_field(
                                            IconButton::new(IconId::new("pencil"))
                                                .label(format!("Rename {label}"))
                                                .size(ControlSize::Sm),
                                            move |out| {
                                                if out.response.clicked() {
                                                    *rename_hit.borrow_mut() =
                                                        Some((id, out.response));
                                                }
                                            },
                                        );
                                    }
                                    // A member row removes its shape from the operation.
                                    if let OpKey::Member { op, shape } = *key {
                                        let hit = &member_remove;
                                        let name = doc
                                            .operations
                                            .iter()
                                            .find(|entry| entry.id == op)
                                            .map(|entry| entry.name.clone())
                                            .unwrap_or_default();
                                        row = row.trailing_field(
                                            IconButton::new(IconId::new("trash"))
                                                .label(format!("Remove #{shape} from {name}"))
                                                .size(ControlSize::Sm),
                                            move |out| {
                                                if out.response.clicked() {
                                                    *hit.borrow_mut() = Some((op, shape));
                                                }
                                            },
                                        );
                                    }
                                    if v.dimmed {
                                        row = row.ink(RowInk::Dimmed);
                                    }
                                }
                                row
                            });
                        events.extend(out.events);
                        // Right-click row menu keeps the old action set.
                        let menu_key = out.menu.as_ref().map(|request| request.key);
                        if let Some(OpKey::Op(index)) = menu_key
                            && let Some(op) = doc.operations.get(index)
                        {
                            let id = op.id;
                            let name = op.name.clone();
                            let count = doc.operations.len();
                            let mut entries: Vec<(String, OpAct)> = Vec::new();
                            entries.push((format!("Rename {name}"), OpAct::Rename));
                            entries.push((format!("Settings {name}"), OpAct::Settings));
                            for preset in crate::operations::OperationPreset::ALL {
                                entries.push((
                                    format!("Set kind {} for {name}", preset.label()),
                                    OpAct::Kind(preset.kind()),
                                ));
                            }
                            if index > 0 {
                                entries.push((format!("Move up {name}"), OpAct::Up));
                            }
                            if index + 1 < count {
                                entries.push((format!("Move down {name}"), OpAct::Down));
                            }
                            entries.push((format!("Delete {name}"), OpAct::Delete));
                            let mut chosen = None;
                            Menu::context(format!("Operation actions for {name}"), &out.response)
                                .show(ui, |ui, _| {
                                    for (label, act) in &entries {
                                        if MenuItem::new(label.clone()).show(ui).ran {
                                            chosen = Some(*act);
                                        }
                                    }
                                });
                            if let Some(act) = chosen {
                                *row_action.borrow_mut() =
                                    Some((id, index, act, out.response.clone()));
                            }
                        }
                        // F2 renames the selected operation, as the Rename menu item does.
                        let f2 = ui.memory(|memory| memory.focused().is_none())
                            && ui.input(|input| input.key_pressed(egui::Key::F2));
                        if f2 && let Some(OpKey::Op(index)) = selection.items.first().copied() {
                            *rename_f2.borrow_mut() = Some((index, out.response.clone()));
                        }
                    });
            });

        self.op_selection = selection;

        if add_to_current {
            self.add_selected_to_current_operation();
        }
        if let Some((id, index, act, anchor)) = row_action.into_inner() {
            match act {
                OpAct::Rename => {
                    self.op_rename_text = self
                        .engine
                        .doc
                        .operations
                        .get(index)
                        .map(|op| op.name.clone())
                        .unwrap_or_default();
                    self.op_rename = Some((id, anchor));
                    self.op_rename_open = true;
                }
                OpAct::Settings => {
                    self.op_settings = Some((id, anchor));
                    self.op_settings_open = true;
                }
                OpAct::Kind(kind) => self.set_operation_kind(id, kind),
                OpAct::Up => self.run_command(Command::Document(DocumentCommand::OperationMove {
                    from: index,
                    to: index - 1,
                })),
                OpAct::Down => {
                    self.run_command(Command::Document(DocumentCommand::OperationMove {
                        from: index,
                        to: index + 1,
                    }))
                }
                OpAct::Delete => {
                    self.run_command(Command::Document(DocumentCommand::OperationDelete { id }))
                }
            }
        }
        if let Some((op, shape)) = member_remove.into_inner() {
            self.run_command(Command::Document(DocumentCommand::OperationRemoveMembers {
                id: op,
                ids: vec![shape],
            }));
        }
        for ev in events {
            match ev {
                CollectionEvent::Open(change) => {
                    if let OpKey::Op(index) = change.key
                        && let Some(op) = self.engine.doc.operations.get(index)
                    {
                        if change.open {
                            self.open_ops.insert(op.id);
                        } else {
                            self.open_ops.remove(&op.id);
                        }
                    }
                }
                CollectionEvent::Activate(OpKey::Op(index)) => {
                    // Double-click highlights the operation's members without
                    // selecting them; a second double-click clears it. Never panics
                    // when a locked/empty operation has no members.
                    if let Some(op_id) = self.engine.doc.operations.get(index).map(|op| op.id) {
                        let target = Highlight::Operation(op_id);
                        self.operation_highlight = if self.operation_highlight == Some(target) {
                            None
                        } else {
                            Some(target)
                        };
                    }
                }
                CollectionEvent::Activate(OpKey::Member { op, shape }) => {
                    // Like an operation row, a member double-click only highlights
                    // its shape (dotted, non-operable); it never selects it.
                    let target = Highlight::Member { op, shape };
                    self.operation_highlight = if self.operation_highlight == Some(target) {
                        None
                    } else {
                        Some(target)
                    };
                }
                CollectionEvent::Dropped {
                    at, op, payload, ..
                } => {
                    let Some(OpKey::Op(index)) = at.key().copied() else {
                        continue;
                    };
                    let Some(target) = self.engine.doc.operations.get(index).map(|op| op.id) else {
                        continue;
                    };
                    if let Some(ShapesDrag(ids)) = payload.get::<ShapesDrag>() {
                        self.add_shapes_to_operation(target, ids);
                    } else if let Some(drag) = payload.get::<MembersDrag>() {
                        // Shift (or the platform copy key) adds without removing from the source.
                        let shift = ui.input(|i| i.modifiers.shift);
                        let copy = matches!(op, craft_behavior::DropOperation::Copy) || shift;
                        let members: Vec<(u64, u64)> = match drag.grabbed {
                            Some(grabbed) if shift => vec![grabbed],
                            _ => drag.members.clone(),
                        };
                        let mut by_source: std::collections::BTreeMap<u64, Vec<u64>> =
                            std::collections::BTreeMap::new();
                        for (from, shape) in members {
                            if from != target {
                                by_source.entry(from).or_default().push(shape);
                            }
                        }
                        for (from, ids) in by_source {
                            self.run_command(Command::Document(
                                DocumentCommand::OperationMoveMembers {
                                    from,
                                    to: target,
                                    ids,
                                    copy,
                                },
                            ));
                        }
                    }
                }
                CollectionEvent::Toggle(
                    EditEvent::Commit { after, .. } | EditEvent::Set { after, .. },
                ) => {
                    let OpKey::Op(index) = after.key else {
                        continue;
                    };
                    if let Some(op) = self.engine.doc.operations.get(index) {
                        if after.column == EYE_COLUMN {
                            self.run_command(Command::Document(
                                DocumentCommand::OperationSetVisible {
                                    id: op.id,
                                    visible: after.on,
                                },
                            ));
                        } else if after.column == LINK_COLUMN {
                            let id = op.id;
                            let name = op.name.clone();
                            let color =
                                crate::operations::matching_profile(op, &self.prefs.profiles)
                                    .map(|profile| profile.color.clone());
                            if after.on {
                                self.detached_ops.remove(&id);
                                if let Some(color) = color {
                                    self.run_command(Command::Document(
                                        DocumentCommand::OperationSetColor {
                                            id,
                                            color: Some(color),
                                        },
                                    ));
                                }
                                self.status = format!("linked operation {name}");
                            } else {
                                self.detached_ops.insert(id);
                                self.status = format!("unlinked operation {name}");
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some((id, anchor)) = swatch_click.into_inner() {
            self.color_popup_value = self
                .engine
                .doc
                .operations
                .iter()
                .find(|op| op.id == id)
                .map(|op| self.operation_colour(op))
                .unwrap_or(egui::Color32::WHITE);
            self.color_popup_dirty = false;
            self.color_popup_open = true;
            self.color_popup = Some((id, anchor));
        }
        if let Some((id, anchor)) = settings_click.into_inner() {
            self.op_settings = Some((id, anchor));
            self.op_settings_open = true;
        }
        if let Some(id) = delete_click.into_inner() {
            self.run_command(Command::Document(DocumentCommand::OperationDelete { id }));
        }
        if let Some((index, anchor)) = rename_f2.into_inner()
            && let Some(op) = self.engine.doc.operations.get(index)
        {
            self.op_rename_text = op.name.clone();
            self.op_rename = Some((op.id, anchor));
            self.op_rename_open = true;
        }
        if let Some((id, anchor)) = rename_click.into_inner()
            && let Some(op) = self.engine.doc.operations.iter().find(|op| op.id == id)
        {
            self.op_rename_text = op.name.clone();
            self.op_rename = Some((id, anchor));
            self.op_rename_open = true;
        }
        if let Some(kind) = bulk {
            self.request_bulk(kind);
        }
        // Ctrl+[ / Ctrl+] move the selected operation up or down the pass order.
        if let Some(OpKey::Op(index)) = self.op_selection.lead {
            let up = ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::OpenBracket));
            let down =
                ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::CloseBracket));
            let to = if up {
                index.checked_sub(1)
            } else if down {
                (index + 1 < self.engine.doc.operations.len()).then_some(index + 1)
            } else {
                None
            };
            if let Some(to) = to {
                self.run_command(Command::Document(DocumentCommand::OperationMove {
                    from: index,
                    to,
                }));
                self.op_selection = Selection::default();
            }
        }
    }
}
