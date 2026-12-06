//! Voxel skyline nesting: rasterise each rotated piece to a cell mask and pack the masks by
//! column heights. Unlike the bounding-box skyline, a concave piece can settle over a gap.

use kurbo::{Affine, BezPath, PathEl, Rect};
use tiny_skia::{
    FillRule, FilterQuality, Paint, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform,
};

/// What a part is made of.
pub(crate) enum Content<'a> {
    /// Filled closed paths and stroked open ones (a shape or an attach group).
    Paths(&'a [BezPath]),
    /// A placed image's RGBA rows: its alpha is the silhouette that occupies the mat.
    Alpha {
        width: u32,
        height: u32,
        rgba: &'a [u8],
    },
}

/// A part to pack: what it is made of, the rectangle it occupies before any turn, and the
/// absolute turns to try.
pub(crate) struct Part<'a> {
    pub content: Content<'a>,
    /// The unturned rectangle: a path's bounds, or an image's placement.
    pub bounds: Rect,
    /// Absolute turns to try, in degrees.
    pub angles: Vec<f64>,
}

pub(crate) struct Packed {
    pub index: usize,
    pub deg: f64,
    /// Top-left of the rotated piece's bounds, in millimetres from the area origin.
    pub x: f64,
    pub y: f64,
}

pub(crate) struct Outcome {
    pub placed: Vec<Packed>,
    pub unplaced: Vec<usize>,
}

struct Solid {
    w: usize,
    h: usize,
    cells: Vec<bool>,
    area: usize,
}

struct Column {
    dx: usize,
    r_min: i32,
    r_max: i32,
}

struct Inflated {
    w: usize,
    h: usize,
    columns: Vec<Column>,
}

struct Angle {
    deg: f64,
    area: usize,
    inflated: Inflated,
}

struct Prepared {
    angles: Vec<Angle>,
    area: usize,
}

/// Packs `parts` into `area` with `cell`-sized voxels and `spacing` millimetres between solids.
/// Returns `None` when the page/cell grid is too large to be useful; callers fall back to the
/// bounding-box skyline.
pub(crate) fn pack(parts: &[Part<'_>], area: Rect, cell: f64, spacing: f64) -> Option<Outcome> {
    if cell <= 0.0 || !cell.is_finite() {
        return None;
    }
    let cols_f = (area.width() / cell + 1e-9).floor();
    let rows_f = (area.height() / cell + 1e-9).floor();
    if cols_f < 1.0 || rows_f < 1.0 {
        return None;
    }
    if cols_f * rows_f > MAX_CELLS as f64 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let cols = cols_f as usize;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let rows = rows_f as usize;
    let radius = if spacing > 0.0 {
        (spacing / (2.0 * cell)).ceil() as usize
    } else {
        0
    };
    let part_budget = MAX_PREP_CELLS / parts.len().max(1);
    let prepared: Vec<Option<Prepared>> = parts
        .iter()
        .map(|part| {
            let mut budget = part_budget;
            prepare(part, cell, radius, &mut budget)
        })
        .collect();
    let mut order: Vec<usize> = (0..parts.len()).collect();
    order.sort_by(|&a, &b| {
        let area = |i: usize| {
            prepared
                .get(i)
                .and_then(Option::as_ref)
                .map_or(0, |p| p.area)
        };
        area(b).cmp(&area(a)).then(a.cmp(&b))
    });

    let mut heights = vec![0_i32; cols];
    let mut placed = Vec::new();
    let mut unplaced = Vec::new();
    for index in order {
        let Some(part) = prepared.get(index).and_then(Option::as_ref) else {
            unplaced.push(index);
            continue;
        };
        let mut best: Option<(i32, usize, i32, usize)> = None;
        for (ai, angle) in part.angles.iter().enumerate() {
            let inf = &angle.inflated;
            if inf.w > cols || inf.h > rows || inf.columns.is_empty() {
                continue;
            }
            let max_x = cols - inf.w;
            for x in 0..=max_x {
                let mut y = 0_i32;
                let mut fits = true;
                for c in &inf.columns {
                    let Some(&h) = heights.get(x + c.dx) else {
                        fits = false;
                        break;
                    };
                    y = y.max(h - c.r_min);
                    if y + inf.h as i32 > rows as i32 {
                        fits = false;
                        break;
                    }
                }
                if !fits {
                    continue;
                }
                let top = y + inf.h as i32;
                let better = best.is_none_or(|(bt, bx, ..)| top < bt || (top == bt && x < bx));
                if better {
                    best = Some((top, x, y, ai));
                }
            }
        }
        let Some((_, x, y, ai)) = best else {
            unplaced.push(index);
            continue;
        };
        let Some(angle) = part.angles.get(ai) else {
            unplaced.push(index);
            continue;
        };
        for c in &angle.inflated.columns {
            if let Some(h) = heights.get_mut(x + c.dx) {
                *h = (*h).max(y + c.r_max + 1);
            }
        }
        placed.push(Packed {
            index,
            deg: angle.deg,
            x: (x as f64 + radius as f64) * cell,
            y: (y as f64 + radius as f64) * cell,
        });
    }
    Some(Outcome { placed, unplaced })
}

const MAX_CELLS: usize = 8_000_000;
/// Total mask cells, inflated cells and dilation writes allowed across one pack attempt, split
/// evenly between parts so preparation does not depend on input order.
const MAX_PREP_CELLS: usize = 64_000_000;

fn prepare(part: &Part<'_>, cell: f64, radius: usize, budget: &mut usize) -> Option<Prepared> {
    if *budget == 0 {
        return None;
    }
    // An image's silhouette is sampled once at the cell grid; each turn only rotates it.
    let alpha = match &part.content {
        Content::Paths(_) => None,
        Content::Alpha {
            width,
            height,
            rgba,
        } => Some(alpha_pixmap(
            *width,
            *height,
            rgba,
            part.bounds,
            cell,
            budget,
        )?),
    };
    let mut out = Vec::new();
    for &deg in &part.angles {
        let rb = turned_bounds(part.bounds, deg);
        let (pw, ph) = ((rb.width() / cell).ceil(), (rb.height() / cell).ceil());
        if !(pw >= 1.0 && ph >= 1.0) {
            continue;
        }
        let Ok(w) = u32::try_from(pw as usize) else {
            continue;
        };
        let Ok(h) = u32::try_from(ph as usize) else {
            continue;
        };
        let cells = (w as usize).saturating_mul(h as usize);
        if cells > MAX_CELLS || cells > *budget {
            continue;
        }
        // Charge rasterisation and extraction before doing the work, so the budget bounds the
        // pixel passes even when a later step rejects this angle.
        *budget -= cells;
        let Some(mut pixmap) = Pixmap::new(w, h) else {
            continue;
        };
        match &part.content {
            Content::Paths(paths) => {
                let rot = Affine::rotate_about(deg.to_radians(), part.bounds.center());
                let transform = Transform::from_scale(1.0 / cell as f32, 1.0 / cell as f32);
                let mut paint = Paint {
                    anti_alias: true,
                    ..Paint::default()
                };
                paint.set_color_rgba8(0, 0, 0, 255);
                for path in paths.iter() {
                    draw(
                        &mut pixmap,
                        &paint,
                        &(rot * path.clone()),
                        rb,
                        cell,
                        transform,
                    );
                }
            }
            Content::Alpha { .. } => {
                let Some(source) = alpha.as_ref() else {
                    continue;
                };
                let centre = part.bounds.center();
                let (cx, cy) = (
                    ((centre.x - part.bounds.x0) / cell) as f32,
                    ((centre.y - part.bounds.y0) / cell) as f32,
                );
                let (ox, oy) = (
                    ((rb.x0 - part.bounds.x0) / cell) as f32,
                    ((rb.y0 - part.bounds.y0) / cell) as f32,
                );
                let transform = Transform::from_rotate_at(deg.to_radians() as f32, cx, cy)
                    .post_translate(-ox, -oy);
                pixmap.draw_pixmap(
                    0,
                    0,
                    source.as_ref(),
                    &PixmapPaint {
                        quality: FilterQuality::Nearest,
                        ..PixmapPaint::default()
                    },
                    transform,
                    None,
                );
            }
        }
        let Some(solid) = solid(&pixmap) else {
            continue;
        };
        let rim = radius.saturating_mul(2);
        let inflated_w = solid.w.saturating_add(rim);
        let inflated_h = solid.h.saturating_add(rim);
        let Some(inflated_cells) = inflated_w.checked_mul(inflated_h) else {
            continue;
        };
        if inflated_cells > MAX_CELLS || inflated_cells > *budget {
            continue;
        }
        *budget -= inflated_cells;
        // The dilation pass writes `span * span` cells per solid cell; charge it before inflate.
        let span = rim.saturating_add(1);
        let dilation = solid.area.saturating_mul(span.saturating_mul(span));
        if dilation > *budget {
            continue;
        }
        *budget -= dilation;
        let area = solid.area;
        let inflated = inflate(&solid, radius);
        out.push(Angle {
            deg,
            area,
            inflated,
        });
    }
    if out.is_empty() {
        return None;
    }
    let area = out.iter().map(|a| a.area).max().unwrap_or(0);
    Some(Prepared { angles: out, area })
}

/// The bounds of `rect` turned about its centre by `deg`, or `rect` itself when upright.
pub(crate) fn turned_bounds(rect: Rect, deg: f64) -> Rect {
    if deg == 0.0 {
        return rect;
    }
    let rot = Affine::rotate_about(deg.to_radians(), rect.center());
    let corners = [
        (rect.x0, rect.y0),
        (rect.x1, rect.y0),
        (rect.x1, rect.y1),
        (rect.x0, rect.y1),
    ]
    .map(|(x, y)| rot * kurbo::Point::new(x, y));
    let xs = corners.map(|p| p.x);
    let ys = corners.map(|p| p.y);
    let (x0, x1) = xs
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(*v), hi.max(*v))
        });
    let (y0, y1) = ys
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(*v), hi.max(*v))
        });
    Rect::new(x0, y0, x1, y1)
}

/// The image's alpha sampled onto the cell grid, premultiplied white: a covered cell is
/// opaque and a transparent one is empty, so the packer sees the silhouette, not the frame.
fn alpha_pixmap(
    width: u32,
    height: u32,
    rgba: &[u8],
    bounds: Rect,
    cell: f64,
    budget: &mut usize,
) -> Option<Pixmap> {
    if width == 0 || height == 0 || !(bounds.width() > 0.0 && bounds.height() > 0.0) {
        return None;
    }
    let sw = (bounds.width() / cell).ceil().max(1.0);
    let sh = (bounds.height() / cell).ceil().max(1.0);
    let cells = (sw as usize).saturating_mul(sh as usize);
    if cells > MAX_CELLS || cells > *budget {
        return None;
    }
    *budget -= cells;
    let (sw, sh) = (sw as u32, sh as u32);
    let mut data = Vec::with_capacity((sw as usize).saturating_mul(sh as usize).saturating_mul(4));
    for y in 0..sh {
        for x in 0..sw {
            let mm_x = bounds.x0 + (f64::from(x) + 0.5) * cell;
            let mm_y = bounds.y0 + (f64::from(y) + 0.5) * cell;
            let px = (((mm_x - bounds.x0) / bounds.width()) * f64::from(width)) as u32;
            let py = (((mm_y - bounds.y0) / bounds.height()) * f64::from(height)) as u32;
            let alpha = rgba
                .get(
                    (py.min(height - 1) as usize * width as usize + px.min(width - 1) as usize) * 4
                        + 3,
                )
                .copied()
                .unwrap_or(0);
            data.extend_from_slice(&[alpha, alpha, alpha, alpha]);
        }
    }
    let size = tiny_skia::IntSize::from_wh(sw, sh)?;
    Pixmap::from_vec(data, size)
}

fn draw(
    pixmap: &mut Pixmap,
    paint: &Paint,
    path: &BezPath,
    rb: Rect,
    cell: f64,
    transform: Transform,
) {
    let mut closed = PathBuilder::new();
    let mut open = PathBuilder::new();
    let mut group: Vec<PathEl> = Vec::new();
    let mut group_closed = false;
    let flush = |group: &mut Vec<PathEl>,
                 closed: &mut bool,
                 target_closed: &mut PathBuilder,
                 target_open: &mut PathBuilder| {
        if let Some(first) = group.first() {
            let target = if *closed { target_closed } else { target_open };
            for el in std::iter::once(first).chain(group.iter().skip(1)) {
                push(target, *el, rb);
            }
        }
        group.clear();
        *closed = false;
    };
    for el in path.elements() {
        match el {
            PathEl::MoveTo(_) => {
                flush(&mut group, &mut group_closed, &mut closed, &mut open);
                group.push(*el);
            }
            PathEl::ClosePath => {
                group_closed = true;
                group.push(*el);
            }
            _ => group.push(*el),
        }
    }
    flush(&mut group, &mut group_closed, &mut closed, &mut open);
    if let Some(path) = closed.finish() {
        pixmap.fill_path(&path, paint, FillRule::Winding, transform, None);
    }
    if let Some(path) = open.finish() {
        let stroke = Stroke {
            width: (cell as f32).max(0.1),
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, paint, &stroke, transform, None);
    }
}

fn push(builder: &mut PathBuilder, el: PathEl, rb: Rect) {
    let x = |p: kurbo::Point| (p.x - rb.x0) as f32;
    let y = |p: kurbo::Point| (p.y - rb.y0) as f32;
    match el {
        PathEl::MoveTo(p) => builder.move_to(x(p), y(p)),
        PathEl::LineTo(p) => builder.line_to(x(p), y(p)),
        PathEl::QuadTo(q, p) => builder.quad_to(x(q), y(q), x(p), y(p)),
        PathEl::CurveTo(a, b, p) => builder.cubic_to(x(a), y(a), x(b), y(b), x(p), y(p)),
        PathEl::ClosePath => builder.close(),
    }
}

fn solid(pixmap: &Pixmap) -> Option<Solid> {
    let w = pixmap.width() as usize;
    let h = pixmap.height() as usize;
    let data = pixmap.data();
    let mut cells = Vec::with_capacity(w * h);
    let mut area = 0;
    let (pixels, _) = data.as_chunks::<4>();
    for pixel in pixels {
        let on = pixel.get(3).is_some_and(|a| *a > 0);
        if on {
            area += 1;
        }
        cells.push(on);
    }
    if area == 0 {
        return None;
    }
    Some(Solid { w, h, cells, area })
}

fn inflate(solid: &Solid, radius: usize) -> Inflated {
    let w = solid.w + radius * 2;
    let h = solid.h + radius * 2;
    let mut cells = vec![false; w * h];
    for y in 0..solid.h {
        for x in 0..solid.w {
            if !solid.cells.get(y * solid.w + x).copied().unwrap_or(false) {
                continue;
            }
            for dy in 0..=radius * 2 {
                for dx in 0..=radius * 2 {
                    if let Some(c) = cells.get_mut((y + dy) * w + x + dx) {
                        *c = true;
                    }
                }
            }
        }
    }
    let mut columns = Vec::new();
    for x in 0..w {
        let mut r_min = None;
        let mut r_max = 0;
        for y in 0..h {
            if cells.get(y * w + x).copied().unwrap_or(false) {
                r_min.get_or_insert(y);
                r_max = y;
            }
        }
        if let Some(r_min) = r_min {
            columns.push(Column {
                dx: x,
                r_min: r_min as i32,
                r_max: r_max as i32,
            });
        }
    }
    Inflated { w, h, columns }
}
