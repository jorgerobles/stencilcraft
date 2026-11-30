use crate::StencilApp;
use crate::rows::{
    GeoKey, GeoRowInfo, GeoSource, RowVisual, ShapesDrag, TagTarget, parent_group, push_shape_row,
    shapes_of_geo_selection,
};
use craft_behavior::{IconId, Selection};
use craft_theme::{ControlSize, Srgba};
use craft_ui::buttons::{Button, IconButton};
use craft_ui::contract::{
    Bind, CollectionEvent, Props as _, Show as _, ShowCollection as _, ShowContainer as _,
};
use craft_ui::list::{List, ListRow, RowEvent, RowInk};
use craft_ui::primitives::IconSpec;
use craft_ui::sections::{Panel, Section};
use eframe::egui;
use stencilcraft_engine::Command;
use stencilcraft_engine::document::DocumentCommand;

impl StencilApp {
    /// Make the Geometry tree follow the shape selection made elsewhere (the canvas):
    /// select those shapes' rows and open the groups that hold them.
    fn sync_geometry_with_selection(&mut self) {
        use stencilcraft_ui_egui::layers;
        if self.selected_shapes == self.geo_synced {
            return;
        }
        let ids = self.selected_shapes.clone();
        let mut keys: Vec<GeoKey> = Vec::with_capacity(ids.len());
        let mut entered_ok = self.entered_group.is_none();
        for &id in &ids {
            if self.engine.doc.get_shape(id).is_none() {
                continue;
            }
            keys.push(GeoKey::Shape(id));
            let chain = self
                .engine
                .doc
                .group_chain(stencilcraft_doc::GroupChild::Shape(id));
            if chain.is_empty() {
                self.open_geo_groups.insert(layers::UNASSIGNED_GROUP);
            }
            for group in chain {
                self.open_geo_groups.insert(group);
                if self.entered_group == Some(group) {
                    entered_ok = true;
                }
            }
        }
        // A selected shape outside the group the tree entered leaves that group.
        if !entered_ok && !keys.is_empty() {
            self.entered_group = None;
        }
        let lead = keys.last().copied();
        let anchor = keys.first().copied();
        self.geo_selection = Selection::new(keys, lead, anchor);
        self.geo_synced = ids;
    }

    /// The Geometry panel: `Document.groups` walked recursively, plus the
    /// derived Unassigned leaf list. Double-click enters a group, click
    /// (shift/marquee deep-)selects, group/ungroup dispatch GroupCreate /
    /// GroupUngroup after the UI pass (D-08).
    pub fn geometry_panel(&mut self, ui: &mut egui::Ui) {
        use stencilcraft_ui_egui::layers::{self, GeoRow};

        self.sync_geometry_with_selection();
        let mut events: Vec<CollectionEvent<GeoKey, RowEvent>> = Vec::new();
        // Tag "…" click: the shape row whose operation tags overflow.
        let tag_click: std::cell::RefCell<Option<(u64, TagTarget, egui::Response)>> =
            std::cell::RefCell::new(None);
        let mut make_group = false;
        let mut ungroup = false;
        let mut assign = false;

        // Snapshot the document into plain rows first: the UI pass never touches
        // self.engine.doc, and commands dispatch only after show() returns.
        let (geo_rows, entered_parent) = {
            let doc = &self.engine.doc;
            let rows = layers::build_geometry_rows(doc, &self.open_geo_groups, self.entered_group);
            let parent = self.entered_group.and_then(|id| parent_group(doc, id));
            (rows, parent)
        };
        let doc = &self.engine.doc;
        let mut row_infos: Vec<GeoRowInfo> = Vec::with_capacity(geo_rows.len());
        let mut visuals: Vec<(GeoKey, RowVisual)> = Vec::with_capacity(geo_rows.len());
        for row in &geo_rows {
            match *row {
                GeoRow::Up => {
                    row_infos.push(GeoRowInfo {
                        key: GeoKey::Up,
                        depth: 0,
                        has_children: false,
                        open: false,
                    });
                    visuals.push((
                        GeoKey::Up,
                        RowVisual {
                            label: "..".to_string(),
                            detail: String::new(),
                            icon: Some(IconId::new("layers")),
                            swatch: None,
                            dimmed: false,
                        },
                    ));
                }
                GeoRow::Group { id, depth } => {
                    let Some(group) = doc.groups.iter().find(|g| g.id == id) else {
                        continue;
                    };
                    let label = if group.name.is_empty() {
                        format!("Group {id}")
                    } else {
                        group.name.clone()
                    };
                    let members = layers::group_member_shapes(doc, id);
                    row_infos.push(GeoRowInfo {
                        key: GeoKey::Group(id),
                        depth,
                        has_children: true,
                        open: self.open_geo_groups.contains(&id),
                    });
                    visuals.push((
                        GeoKey::Group(id),
                        RowVisual {
                            detail: format!("{} shapes", members.len()),
                            label,
                            icon: Some(IconId::new("layers")),
                            swatch: None,
                            dimmed: false,
                        },
                    ));
                }
                GeoRow::Shape { id, depth } => {
                    push_shape_row(doc, &mut row_infos, &mut visuals, id, depth);
                }
                GeoRow::UnassignedShape { id } => {
                    push_shape_row(doc, &mut row_infos, &mut visuals, id, 1);
                }
                GeoRow::UnassignedGroup => {
                    row_infos.push(GeoRowInfo {
                        key: GeoKey::Unassigned,
                        depth: 0,
                        has_children: true,
                        open: self.open_geo_groups.contains(&layers::UNASSIGNED_GROUP),
                    });
                    visuals.push((
                        GeoKey::Unassigned,
                        RowVisual {
                            label: "Layer 0".to_string(),
                            detail: String::new(),
                            icon: Some(IconId::new("layers")),
                            swatch: None,
                            dimmed: false,
                        },
                    ));
                }
            }
        }
        let mut selection = std::mem::take(&mut self.geo_selection);
        let selected_keys: Vec<GeoKey> = selection.items.clone();
        let source = GeoSource { rows: &row_infos };

        Panel::new("Geometry")
            .footer(|ui, _| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if IconButton::new(IconId::new("plus"))
                        .label("Add shape")
                        .show(ui)
                        .response
                        .clicked()
                    {
                        assign = true;
                    }
                    if IconButton::new(IconId::new("plus"))
                        .label("Group selection")
                        .enabled(!selected_keys.is_empty())
                        .show(ui)
                        .response
                        .clicked()
                    {
                        make_group = true;
                    }
                    if IconButton::new(IconId::new("trash"))
                        .label("Ungroup selected")
                        .enabled(!selected_keys.is_empty())
                        .show(ui)
                        .response
                        .clicked()
                    {
                        ungroup = true;
                    }
                });
            })
            .show(ui, |ui, _| {
                let _ = Section::fixed("Geometry")
                    .id_salt("geometry-tree-header")
                    .show(ui, |ui, _| {
                        let out = List::new("Geometry")
                            .id_salt("geometry-tree")
                            .tree(true)
                            // Shape rows drag onto an Operations row; the list never reorders.
                            .drag_payload(|drag: &craft_ui::contract::ListDrag<GeoKey>| {
                                let ids: Vec<u64> = drag
                                    .keys
                                    .iter()
                                    .filter_map(|key| match key {
                                        GeoKey::Shape(id) => Some(*id),
                                        _ => None,
                                    })
                                    .collect();
                                (!ids.is_empty()).then_some(ShapesDrag(ids))
                            })
                            .natural_height(true)
                            .selection(Bind::bound(&mut selection))
                            .show_items(ui, &source, &mut |key, icx| {
                                let row_key = *key;
                                let visual =
                                    visuals.iter().find(|(k, _)| *k == row_key).map(|(_, v)| v);
                                let mut row = ListRow::new(
                                    visual.map(|v| v.label.clone()).unwrap_or_default(),
                                )
                                .cells(icx.cells());
                                // Depth and disclosure are the host's to declare.
                                if let Some(info) = row_infos.iter().find(|r| r.key == row_key) {
                                    row = row.depth(info.depth);
                                    if info.has_children {
                                        row = row.group(info.open);
                                    }
                                }
                                if let Some(v) = visual {
                                    if !v.detail.is_empty() {
                                        row = row.detail(v.detail.clone());
                                    }
                                    if let Some(icon) = &v.icon {
                                        row = row.icon(IconSpec::svg(icon.clone()));
                                    }
                                    // Contextual operation pills on a shape row.
                                    if let GeoKey::Shape(id) = row_key {
                                        let label = v.label.clone();
                                        let tags = layers::operation_tags(doc, id);
                                        for op in tags
                                            .iter()
                                            .filter_map(|i| doc.operations.get(*i))
                                            .take(3)
                                        {
                                            let hit = &tag_click;
                                            let name = op.name.clone();
                                            let op_id = op.id;
                                            // A compact chip in the operation's colour; the ink
                                            // (white or black) is picked for contrast.
                                            // The colour the canvas paints this operation in, which
                                            // is also its swatch in the Operations panel.
                                            let tint = craft_theme::Rgba::from(Srgba::from(
                                                self.operation_colour(op),
                                            ));
                                            // Paints just the name; the full phrase stays the
                                            // accessible name.
                                            row = row.trailing_field(
                                                Button::new(format!("Operation {name} on {label}"))
                                                    .painted(name.clone())
                                                    .size(ControlSize::Sm)
                                                    .tint(tint),
                                                move |out| {
                                                    if out.response.clicked() {
                                                        *hit.borrow_mut() = Some((
                                                            id,
                                                            TagTarget::Operation(op_id),
                                                            out.response,
                                                        ));
                                                    }
                                                },
                                            );
                                        }
                                        if tags.len() > 3 {
                                            let hit = &tag_click;
                                            row = row.trailing_field(
                                                IconButton::new(IconId::new("more"))
                                                    .label(format!("More operations for {label}"))
                                                    .size(ControlSize::Sm),
                                                move |out| {
                                                    if out.response.clicked() {
                                                        *hit.borrow_mut() = Some((
                                                            id,
                                                            TagTarget::Overflow,
                                                            out.response,
                                                        ));
                                                    }
                                                },
                                            );
                                        }
                                    }
                                    if v.dimmed {
                                        row = row.ink(RowInk::Dimmed);
                                    }
                                }
                                row
                            });
                        events.extend(out.events);
                    });
            });

        self.geo_selection = selection;

        if assign {
            self.assign_dialog = true;
        }

        // Deep-select: a selected group stands for every shape it holds.
        let shapes = {
            let doc = &self.engine.doc;
            shapes_of_geo_selection(doc, &self.geo_selection.items)
        };
        if !shapes.is_empty() && shapes != self.selected_shapes {
            self.select_exact(shapes);
        }
        // The tree itself made (or left) this selection: nothing to follow.
        self.geo_synced = self.selected_shapes.clone();

        for ev in events {
            match ev {
                CollectionEvent::Open(change) => match change.key {
                    GeoKey::Group(id) => {
                        if change.open {
                            self.open_geo_groups.insert(id);
                        } else {
                            self.open_geo_groups.remove(&id);
                        }
                    }
                    GeoKey::Unassigned => {
                        if change.open {
                            self.open_geo_groups.insert(layers::UNASSIGNED_GROUP);
                        } else {
                            self.open_geo_groups.remove(&layers::UNASSIGNED_GROUP);
                        }
                    }
                    _ => {}
                },
                // Double-click enters a group; on the ".." row it goes back up.
                CollectionEvent::Activate(GeoKey::Group(id)) => {
                    self.entered_group = Some(id);
                    self.open_geo_groups.insert(id);
                }
                CollectionEvent::Activate(GeoKey::Up) => {
                    self.entered_group = entered_parent;
                }
                _ => {}
            }
        }

        if make_group {
            let doc = &self.engine.doc;
            let mut ids = Vec::new();
            let mut groups = Vec::new();
            for key in &self.geo_selection.items {
                match key {
                    GeoKey::Shape(id) => ids.push(*id),
                    GeoKey::Group(id) => groups.push(*id),
                    GeoKey::Up | GeoKey::Unassigned => {}
                }
            }
            let _ = doc;
            if ids.len() + groups.len() >= 2 {
                let name = format!("Group {}", self.engine.doc.groups.len() + 1);
                self.run_command(Command::Document(DocumentCommand::GroupCreate {
                    ids,
                    groups,
                    name,
                }));
            } else {
                self.status = "select two or more shapes or groups to group".to_string();
            }
        }
        if ungroup {
            for key in self.geo_selection.items.clone() {
                if let GeoKey::Group(id) = key {
                    self.run_command(Command::Document(DocumentCommand::GroupUngroup { id }));
                }
            }
        }
        if let Some((shape, target, anchor)) = tag_click.into_inner() {
            self.tag_popup = Some((shape, target, anchor));
            self.tag_popup_open = true;
        }
    }
}
