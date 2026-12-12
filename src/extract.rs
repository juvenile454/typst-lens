use std::collections::HashMap;

use typst::introspection::{Location, Tag};
use typst::layout::{Abs, Frame, FrameItem, FrameKind, GroupItem, Point, Rect, Size, Transform};
use typst::pdf::{ArtifactElem, ArtifactKind};
use typst::syntax::Span;
use typst::text::{TextItem, is_default_ignorable};
use typst::visualize::{Color, Curve, CurveItem, Geometry, Paint, Shape};
use typst_layout::{Page, PagedDocument};

use crate::model::{
    Box2D, ContainerChild, ContainerKind, ContainerModel, FillKind, MissingGlyphItem, PageModel,
    PaintLayer, Rgba, TextFlags, TextRun,
};
use crate::world::LensWorld;

#[derive(Debug, Copy, Clone)]
enum ClipState {
    Unclipped,
    Rect(Box2D),
    Empty,
}

impl ClipState {
    fn intersect_rect(self, rect: Box2D) -> Self {
        match self {
            Self::Unclipped => Self::Rect(rect),
            Self::Rect(prev) => match prev.intersect(&rect) {
                Some(inter) => Self::Rect(inter),
                None => Self::Empty,
            },
            Self::Empty => Self::Empty,
        }
    }

    fn clip_box(self, b: Box2D) -> Option<Box2D> {
        match self {
            Self::Unclipped => Some(b),
            Self::Rect(c) => b.intersect(&c),
            Self::Empty => None,
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum TrackedTag {
    Equation,
    Artifact(ArtifactKind),
    Raw(usize),
}

/// Nesting counters for open `pdf.artifact` elements, split by the [`ArtifactKind`] groups the
/// rules distinguish. Counters (instead of booleans) keep nested artifacts balanced.
#[derive(Debug, Default, Copy, Clone)]
struct ArtifactDepths {
    any: usize,
    background: usize,
    watermark: usize,
    header_or_footer: usize,
}

impl ArtifactDepths {
    fn enter(&mut self, kind: ArtifactKind) {
        self.any += 1;
        if let Some(counter) = self.kind_counter(kind) {
            *counter += 1;
        }
    }

    fn leave(&mut self, kind: ArtifactKind) {
        self.any = self.any.saturating_sub(1);
        if let Some(counter) = self.kind_counter(kind) {
            *counter = counter.saturating_sub(1);
        }
    }

    fn kind_counter(&mut self, kind: ArtifactKind) -> Option<&mut usize> {
        match kind {
            ArtifactKind::Background => Some(&mut self.background),
            ArtifactKind::Watermark => Some(&mut self.watermark),
            ArtifactKind::Header | ArtifactKind::Footer => Some(&mut self.header_or_footer),
            _ => None,
        }
    }
}

/// Cross-page tag state for Typst's balanced pre-order `Tag::Start` / `Tag::End` stream.
///
/// `Tag::End(loc, ..)` carries the [`Location`] of the element opened by the matching
/// `Tag::Start(elem, ..)` (`elem.location()`), so open elements are keyed by location.
#[derive(Default)]
struct TagState {
    active: HashMap<Location, TrackedTag>,
    eq_depth: usize,
    artifacts: ArtifactDepths,
    raw_stack: Vec<usize>,
    next_raw_id: usize,
}

impl TagState {
    fn visit(&mut self, tag: &Tag) {
        match tag {
            Tag::Start(elem, _) => {
                let Some(loc) = elem.location() else {
                    return;
                };
                if let Some(artifact) = elem.to_packed::<ArtifactElem>() {
                    // Realization materializes settable fields (incl. `set pdf.artifact(..)`)
                    // into the tagged element; an unset field means Typst's default `Other`.
                    let kind = artifact.kind.as_option().unwrap_or_default();
                    self.artifacts.enter(kind);
                    self.active.insert(loc, TrackedTag::Artifact(kind));
                    return;
                }
                match elem.elem().name() {
                    "equation" => {
                        self.eq_depth += 1;
                        self.active.insert(loc, TrackedTag::Equation);
                    }
                    "raw" => {
                        let id = self.next_raw_id;
                        self.next_raw_id += 1;
                        self.raw_stack.push(id);
                        self.active.insert(loc, TrackedTag::Raw(id));
                    }
                    _ => {}
                }
            }
            Tag::End(loc, _, _) => {
                if let Some(kind) = self.active.remove(loc) {
                    match kind {
                        TrackedTag::Equation => {
                            self.eq_depth = self.eq_depth.saturating_sub(1);
                        }
                        TrackedTag::Artifact(kind) => self.artifacts.leave(kind),
                        TrackedTag::Raw(id) => {
                            if let Some(pos) = self.raw_stack.iter().rposition(|&x| x == id) {
                                self.raw_stack.remove(pos);
                            }
                        }
                    }
                }
            }
        }
    }

    fn in_equation(&self) -> bool {
        self.eq_depth > 0
    }

    fn in_artifact(&self) -> bool {
        self.artifacts.any > 0
    }

    fn in_background(&self) -> bool {
        self.artifacts.background > 0
    }

    fn in_watermark(&self) -> bool {
        self.artifacts.watermark > 0
    }

    fn in_header_or_footer(&self) -> bool {
        self.artifacts.header_or_footer > 0
    }

    fn current_raw_id(&self) -> Option<usize> {
        self.raw_stack.last().copied()
    }
}

/// Extracts all laid-out pages of a compiled Typst [`PagedDocument`] into Typst-free [`PageModel`]s.
pub fn extract_document(world: &LensWorld, doc: &PagedDocument) -> Vec<PageModel> {
    let mut tags = TagState::default();
    doc.pages()
        .iter()
        .enumerate()
        .map(|(idx, page)| extract_page(world, idx + 1, page, &mut tags))
        .collect()
}

fn extract_page(
    world: &LensWorld,
    page_number: usize,
    page: &Page,
    tags: &mut TagState,
) -> PageModel {
    let size = page.frame.size();
    let page_rect = Box2D::from_xywh(0.0, 0.0, size.x.to_pt(), size.y.to_pt());
    let bleed_rect = Box2D {
        x0: -page.bleed.left.to_pt(),
        y0: -page.bleed.top.to_pt(),
        x1: size.x.to_pt() + page.bleed.right.to_pt(),
        y1: size.y.to_pt() + page.bleed.bottom.to_pt(),
    };

    let mut paint_layers = Vec::new();
    match page.fill_or_white() {
        Some(Paint::Solid(c)) => paint_layers.push(PaintLayer::Solid {
            bbox: bleed_rect,
            color: rgba_from_color(&c),
        }),
        Some(Paint::Gradient(_)) => paint_layers.push(PaintLayer::Unclear {
            bbox: bleed_rect,
            reason: "gradient",
        }),
        Some(Paint::Tiling(_)) => paint_layers.push(PaintLayer::Unclear {
            bbox: bleed_rect,
            reason: "tiling",
        }),
        None => paint_layers.push(PaintLayer::Unclear {
            bbox: bleed_rect,
            reason: "page-transparent",
        }),
    }

    let mut walker = PageWalker {
        world,
        tags,
        missing_glyphs: Vec::new(),
        texts: Vec::new(),
        containers: Vec::new(),
        paint_layers,
    };

    let mut active_containers = Vec::new();
    walker.walk_frame(
        &page.frame,
        Transform::identity(),
        ClipState::Unclipped,
        &mut active_containers,
    );

    PageModel {
        page_number,
        page_rect,
        bleed_rect,
        missing_glyphs: walker.missing_glyphs,
        texts: walker.texts,
        containers: walker.containers,
        paint_layers: walker.paint_layers,
    }
}

struct PageWalker<'a> {
    world: &'a LensWorld,
    tags: &'a mut TagState,
    missing_glyphs: Vec<MissingGlyphItem>,
    texts: Vec<TextRun>,
    containers: Vec<ContainerModel>,
    paint_layers: Vec<PaintLayer>,
}

impl PageWalker<'_> {
    fn walk_frame(
        &mut self,
        frame: &Frame,
        ts: Transform,
        clip: ClipState,
        active_containers: &mut Vec<usize>,
    ) {
        for (pos, item) in frame.items() {
            let item_ts = ts.pre_concat(Transform::translate(pos.x, pos.y));
            match item {
                FrameItem::Tag(tag) => self.tags.visit(tag),
                FrameItem::Group(group) => {
                    self.walk_group(group, item_ts, clip, active_containers);
                }
                FrameItem::Text(text) => {
                    self.visit_text(text, item_ts, clip, active_containers);
                }
                FrameItem::Shape(shape, _) => {
                    self.visit_shape(shape, item_ts, clip);
                }
                FrameItem::Image(_, size, _) => {
                    self.visit_image(*size, item_ts, clip);
                }
                FrameItem::Link(_, _) => {}
            }
        }
    }

    fn walk_group(
        &mut self,
        group: &GroupItem,
        group_origin_ts: Transform,
        parent_clip: ClipState,
        active_containers: &mut Vec<usize>,
    ) {
        let combined_ts = group_origin_ts.pre_concat(group.transform);
        let fsize = group.frame.size();
        let local_box = Box2D::from_xywh(0.0, 0.0, fsize.x.to_pt(), fsize.y.to_pt());
        let world_box = transform_box(local_box, combined_ts);

        let new_clip = if let Some(curve) = &group.clip {
            let cb = transform_box(box_from_rect(curve.bbox(None)), combined_ts);
            parent_clip.intersect_rect(cb)
        } else {
            parent_clip
        };

        let container_span = find_first_shape_span(&group.frame).unwrap_or_else(Span::detached);
        let container_location = self.world.resolve_span(container_span);
        let mut pushed_container = false;

        if let Some(curve) = &group.clip {
            let cb = transform_box(box_from_rect(curve.bbox(None)), combined_ts);
            let is_image_cover_clip = is_single_image_group(&group.frame);
            let idx = self.containers.len();
            self.containers.push(ContainerModel {
                kind: ContainerKind::Clip,
                bbox: cb,
                is_image_cover_clip,
                container_location,
                child_texts: Vec::new(),
            });
            active_containers.push(idx);
            pushed_container = true;
        } else {
            // Do NOT blindly skip depth == 0 Hard frames: on single-column pages, Typst inlines
            // the page inner frame so top-level #block / #box sit directly at depth 0.
            let is_hard = group.frame.kind() == FrameKind::Hard;
            let is_rect_container = !is_hard
                && fsize.x.to_pt() > 1.0
                && fsize.y.to_pt() > 1.0
                && has_matching_container_shape(&group.frame);

            if (is_hard || is_rect_container) && fsize.x.to_pt() > 0.5 && fsize.y.to_pt() > 0.5 {
                let idx = self.containers.len();
                self.containers.push(ContainerModel {
                    kind: if is_hard {
                        ContainerKind::HardBlock
                    } else {
                        ContainerKind::RectGroup
                    },
                    bbox: world_box,
                    is_image_cover_clip: false,
                    container_location,
                    child_texts: Vec::new(),
                });
                active_containers.push(idx);
                pushed_container = true;
            }
        }

        self.walk_frame(&group.frame, combined_ts, new_clip, active_containers);

        if pushed_container {
            active_containers.pop();
        }
    }

    fn visit_text(
        &mut self,
        text: &TextItem,
        ts: Transform,
        clip: ClipState,
        active_containers: &[usize],
    ) {
        if text.glyphs.is_empty() {
            return;
        }

        let font_info = text.font.font().info();
        let font_family = font_info.family.clone();

        // Always inspect missing glyphs FIRST, even if the glyph has zero ink bbox!
        for g in &text.glyphs {
            if g.id == 0 {
                let slice = &text.text[g.range()];
                if slice.is_empty()
                    || slice
                        .chars()
                        .all(|c| c.is_whitespace() || is_default_ignorable(c))
                {
                    continue;
                }
                let codepoints = slice
                    .chars()
                    .map(|c| format!("U+{:04X}", c as u32))
                    .collect();
                self.missing_glyphs.push(MissingGlyphItem {
                    text: slice.to_string(),
                    codepoints,
                    font_family: font_family.clone(),
                    location: self.world.resolve_span(g.span.0),
                });
            }
        }

        let raw_ink = box_from_rect(text.bbox());
        if !raw_ink.is_finite() {
            // Pure whitespace / zero-ink run: no visible geometry for layout or contrast rules.
            return;
        }

        let ink_bbox = transform_box(raw_ink, ts);
        let cap_h = text.font.metrics().cap_height.at(text.size).to_pt();
        let local_cap = Box2D {
            x0: raw_ink.x0,
            y0: -cap_h,
            x1: raw_ink.x1,
            y1: 0.0,
        };
        let cap_bbox = transform_box(local_cap, ts);
        let visible_bbox = clip.clip_box(ink_bbox);

        let span = text
            .glyphs
            .iter()
            .map(|g| g.span.0)
            .find(|s| !s.is_detached())
            .unwrap_or_else(Span::detached);
        let location = self.world.resolve_span(span);

        let is_math_font = font_family.to_ascii_lowercase().contains("math");
        let raw_block_id = self.tags.current_raw_id();
        let flags = TextFlags {
            in_equation: self.tags.in_equation() || is_math_font,
            in_artifact: self.tags.in_artifact(),
            in_background: self.tags.in_background(),
            in_raw: raw_block_id.is_some(),
            rotated_or_skewed: is_rotated_or_skewed(ts),
            in_watermark: self.tags.in_watermark(),
            in_header_or_footer: self.tags.in_header_or_footer(),
        };

        let fill = match &text.fill {
            Paint::Solid(c) => FillKind::Solid(rgba_from_color(c)),
            Paint::Gradient(_) | Paint::Tiling(_) => FillKind::NonSolid,
        };

        let is_bold = font_info.variant.weight.to_number() >= 700;
        let text_idx = self.texts.len();
        self.texts.push(TextRun {
            ink_bbox,
            cap_bbox,
            visible_bbox,
            text: text.text.to_string(),
            font_family,
            font_size_pt: effective_font_size_pt(text.size.to_pt(), ts),
            is_bold,
            fill,
            flags,
            raw_block_id,
            layer_snapshot_len: self.paint_layers.len(),
            location,
        });

        register_text_in_containers(&mut self.containers, active_containers, text_idx, cap_bbox);
    }

    fn visit_shape(&mut self, shape: &Shape, ts: Transform, clip: ClipState) {
        let Some(fill) = &shape.fill else {
            return;
        };
        if matches!(shape.geometry, Geometry::Line(_)) {
            return;
        }
        let local_bb = box_from_rect(shape.bbox(false));
        if !local_bb.is_finite() {
            return;
        }
        let world_bb = transform_box(local_bb, ts);
        let Some(clipped_bb) = clip.clip_box(world_bb) else {
            return;
        };
        if clipped_bb.width() < 2.0 || clipped_bb.height() < 2.0 {
            return;
        }

        match fill {
            Paint::Solid(c) => {
                let is_simple_area = match &shape.geometry {
                    Geometry::Rect(_) => true,
                    Geometry::Curve(curve) => is_simple_solid_curve(curve),
                    Geometry::Line(_) => false,
                };
                if is_simple_area {
                    self.paint_layers.push(PaintLayer::Solid {
                        bbox: clipped_bb,
                        color: rgba_from_color(c),
                    });
                } else {
                    self.paint_layers.push(PaintLayer::Unclear {
                        bbox: clipped_bb,
                        reason: "complex-curve",
                    });
                }
            }
            Paint::Gradient(_) => {
                self.paint_layers.push(PaintLayer::Unclear {
                    bbox: clipped_bb,
                    reason: "gradient",
                });
            }
            Paint::Tiling(_) => {
                self.paint_layers.push(PaintLayer::Unclear {
                    bbox: clipped_bb,
                    reason: "tiling",
                });
            }
        }
    }

    fn visit_image(&mut self, size: Size, ts: Transform, clip: ClipState) {
        let local_bb = Box2D::from_xywh(0.0, 0.0, size.x.to_pt(), size.y.to_pt());
        let world_bb = transform_box(local_bb, ts);
        if let Some(vis) = clip.clip_box(world_bb) {
            self.paint_layers.push(PaintLayer::Unclear {
                bbox: vis,
                reason: "image",
            });
        }
    }
}

/// Registers a text run in every active ancestor container (K3).
///
/// Walks `active_containers` read-only from the innermost to the outermost container. Each
/// container receives the part of `cap_bbox` that is still visible after all clips *strictly
/// inside* it:
/// - a clip itself sees the unclipped run, so `layout/clipped-overflow` measures the full
///   clipping;
/// - ancestors of a clip only see the visible remainder; a run clipped away entirely is not
///   registered in those ancestors at all;
/// - a clip *above* a block never shortens the block's own child box, because the block is
///   visited before the clip.
///
/// Image-cover clips (`image(fit: "cover")`) never clip text and are therefore skipped.
fn register_text_in_containers(
    containers: &mut [ContainerModel],
    active_containers: &[usize],
    text_idx: usize,
    cap_bbox: Box2D,
) {
    let mut running_bbox = Some(cap_bbox);
    for &cid in active_containers.iter().rev() {
        let Some(eff) = running_bbox else {
            break;
        };
        let container = &mut containers[cid];
        container.child_texts.push(ContainerChild {
            text_idx,
            effective_cap_bbox: eff,
        });
        if container.kind == ContainerKind::Clip && !container.is_image_cover_clip {
            running_bbox = clip_child_box(eff, &container.bbox);
        }
    }
}

/// Intersects a child box with a clip box. A box fully inside the clip is returned unchanged, so
/// degenerate (zero-area) cap boxes are not dropped by the strict [`Box2D::intersect`].
fn clip_child_box(child: Box2D, clip: &Box2D) -> Option<Box2D> {
    if child.x0 >= clip.x0 && child.y0 >= clip.y0 && child.x1 <= clip.x1 && child.y1 <= clip.y1 {
        Some(child)
    } else {
        child.intersect(clip)
    }
}

/// Font size as rendered on the page: the nominal size scaled by the transform's vertical axis
/// (length of the transformed unit y-vector `(kx, sy)`). `scale(50%)` halves the size, while pure
/// rotations keep it.
fn effective_font_size_pt(size_pt: f64, ts: Transform) -> f64 {
    let scale_y = ts.kx.get().hypot(ts.sy.get());
    size_pt * if scale_y > 1e-6 { scale_y } else { 1.0 }
}

fn box_from_rect(r: Rect) -> Box2D {
    let x0 = r.min.x.to_pt();
    let y0 = r.min.y.to_pt();
    let x1 = r.max.x.to_pt();
    let y1 = r.max.y.to_pt();
    Box2D {
        x0: x0.min(x1),
        y0: y0.min(y1),
        x1: x0.max(x1),
        y1: y0.max(y1),
    }
}

fn transform_box(b: Box2D, ts: Transform) -> Box2D {
    let corners = [
        Point::new(Abs::pt(b.x0), Abs::pt(b.y0)).transform(ts),
        Point::new(Abs::pt(b.x1), Abs::pt(b.y0)).transform(ts),
        Point::new(Abs::pt(b.x0), Abs::pt(b.y1)).transform(ts),
        Point::new(Abs::pt(b.x1), Abs::pt(b.y1)).transform(ts),
    ];
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for c in corners {
        x0 = x0.min(c.x.to_pt());
        y0 = y0.min(c.y.to_pt());
        x1 = x1.max(c.x.to_pt());
        y1 = y1.max(c.y.to_pt());
    }
    Box2D { x0, y0, x1, y1 }
}

fn is_rotated_or_skewed(ts: Transform) -> bool {
    ts.kx.get().abs() > 1e-4 || ts.ky.get().abs() > 1e-4
}

fn rgba_from_color(c: &Color) -> Rgba {
    let rgb = c.to_rgb();
    Rgba::new(
        rgb.red as f64,
        rgb.green as f64,
        rgb.blue as f64,
        rgb.alpha as f64,
    )
}

fn find_first_shape_span(frame: &Frame) -> Option<Span> {
    for (_, item) in frame.items() {
        if let FrameItem::Shape(_, span) = item
            && !span.is_detached()
        {
            return Some(*span);
        }
    }
    None
}

/// Detects `image(..., fit: "cover")` clips emitted by `typst-layout/src/image.rs`.
fn is_single_image_group(frame: &Frame) -> bool {
    let mut saw_image = false;
    for (_, item) in frame.items() {
        match item {
            FrameItem::Tag(_) => continue,
            FrameItem::Image(_, _, _) if !saw_image => saw_image = true,
            _ => return false,
        }
    }
    saw_image
}

/// Detects `#rect`/`#square`/`#ellipse`/`#circle` groups which stay `FrameKind::Soft` in Typst
/// 0.15.1 but carry a container-sized `Shape` at `(0, 0)` together with text/group children.
fn has_matching_container_shape(frame: &Frame) -> bool {
    let fw = frame.width().to_pt();
    let fh = frame.height().to_pt();
    let mut has_bg_shape = false;
    let mut has_content = false;
    for (pos, item) in frame.items() {
        match item {
            FrameItem::Shape(shape, _) => {
                if matches!(shape.geometry, Geometry::Rect(_) | Geometry::Curve(_)) {
                    let bb = box_from_rect(shape.bbox(false));
                    if pos.x.to_pt().abs() <= 5.0
                        && pos.y.to_pt().abs() <= 5.0
                        && (bb.width() - fw).abs() <= 10.0
                        && (bb.height() - fh).abs() <= 10.0
                    {
                        has_bg_shape = true;
                    }
                }
            }
            FrameItem::Text(_) | FrameItem::Group(_) => {
                has_content = true;
            }
            _ => {}
        }
    }
    has_bg_shape && has_content
}

/// Distinguishes simple solid background containers (rounded rectangles, axis-aligned rectangles,
/// simple ellipses) from complex curves (multi-subpath donuts/rings, arrows, polygons, stars).
fn is_simple_solid_curve(curve: &Curve) -> bool {
    let items = &curve.0;
    if items.len() < 4 || items.len() > 10 {
        return false;
    }
    let mut moves = 0usize;
    let mut closes = 0usize;
    let mut lines = 0usize;
    let mut cubics = 0usize;
    let mut axis_aligned_lines = true;
    let mut start: Option<Point> = None;
    let mut current: Option<Point> = None;

    for item in items {
        match *item {
            CurveItem::Move(p) => {
                moves += 1;
                if start.is_none() {
                    start = Some(p);
                }
                current = Some(p);
            }
            CurveItem::Line(p) => {
                lines += 1;
                if let Some(prev) = current {
                    let dx = (p.x - prev.x).to_pt().abs();
                    let dy = (p.y - prev.y).to_pt().abs();
                    if dx > 0.05 && dy > 0.05 {
                        axis_aligned_lines = false;
                    }
                }
                current = Some(p);
            }
            CurveItem::Cubic(_, _, p) => {
                cubics += 1;
                current = Some(p);
            }
            CurveItem::Close => {
                closes += 1;
            }
        }
    }

    if moves != 1 || closes > 1 {
        return false;
    }
    let closed_loop = closes == 1
        || matches!(
            (start, current),
            (Some(s), Some(e))
                if (s.x - e.x).to_pt().abs() <= 0.05 && (s.y - e.y).to_pt().abs() <= 0.05
        );
    if !closed_loop {
        return false;
    }
    // Rounded rectangle or axis-aligned rectangle (1..=4 axis-aligned edges, 0..=4 corner arcs)
    if axis_aligned_lines && cubics <= 4 && lines <= 4 {
        return true;
    }
    // Standard 4-cubic ellipse/circle (Curve::ellipse)
    lines == 0 && cubics == 4
}

#[cfg(test)]
mod tests {
    use typst::layout::{Angle, Ratio};

    use super::*;

    #[test]
    fn simple_solid_curve_classifies_rounded_rect_and_rejects_donut_and_triangle() {
        // Simple closed axis-aligned rect via Curve
        let mut rect = Curve::new();
        rect.move_(Point::new(Abs::pt(0.0), Abs::pt(0.0)));
        rect.line(Point::new(Abs::pt(100.0), Abs::pt(0.0)));
        rect.line(Point::new(Abs::pt(100.0), Abs::pt(40.0)));
        rect.line(Point::new(Abs::pt(0.0), Abs::pt(40.0)));
        rect.close();
        assert!(is_simple_solid_curve(&rect));

        // Ellipse (Curve::ellipse)
        let ellipse = Curve::ellipse(Size::new(Abs::pt(40.0), Abs::pt(40.0)));
        assert!(is_simple_solid_curve(&ellipse));

        // Triangle (diagonal edge) -> complex / unclear
        let mut tri = Curve::new();
        tri.move_(Point::new(Abs::pt(0.0), Abs::pt(0.0)));
        tri.line(Point::new(Abs::pt(50.0), Abs::pt(40.0)));
        tri.line(Point::new(Abs::pt(0.0), Abs::pt(40.0)));
        tri.close();
        assert!(!is_simple_solid_curve(&tri));

        // Multi-subpath donut/ring -> complex / unclear
        let mut donut = Curve::new();
        donut.move_(Point::new(Abs::pt(0.0), Abs::pt(0.0)));
        donut.line(Point::new(Abs::pt(100.0), Abs::pt(0.0)));
        donut.line(Point::new(Abs::pt(100.0), Abs::pt(100.0)));
        donut.close();
        donut.move_(Point::new(Abs::pt(20.0), Abs::pt(20.0)));
        donut.line(Point::new(Abs::pt(80.0), Abs::pt(20.0)));
        donut.close();
        assert!(!is_simple_solid_curve(&donut));
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-6,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn effective_font_size_follows_vertical_scale_but_not_rotation() {
        let moved = Transform::translate(Abs::pt(30.0), Abs::pt(40.0));
        assert_close(effective_font_size_pt(12.0, Transform::identity()), 12.0);
        assert_close(effective_font_size_pt(12.0, moved), 12.0);

        let half = Transform::scale(Ratio::new(0.5), Ratio::new(0.5));
        assert_close(effective_font_size_pt(20.0, half), 10.0);
        assert_close(effective_font_size_pt(20.0, moved.pre_concat(half)), 10.0);

        let grow = Transform::scale(Ratio::new(1.3), Ratio::new(1.3));
        assert_close(effective_font_size_pt(10.0, grow), 13.0);

        let rot = Transform::rotate(Angle::deg(-90.0));
        assert_close(effective_font_size_pt(10.0, rot), 10.0);
        assert_close(
            effective_font_size_pt(10.0, Transform::rotate(Angle::deg(30.0))),
            10.0,
        );
        // Rotation combined with scaling keeps only the scale factor.
        assert_close(effective_font_size_pt(10.0, rot.pre_concat(half)), 5.0);

        // A degenerate (collapsed) transform falls back to the nominal size.
        let collapsed = Transform::scale(Ratio::new(1.0), Ratio::new(0.0));
        assert_close(effective_font_size_pt(10.0, collapsed), 10.0);
    }

    fn container(kind: ContainerKind, bbox: Box2D) -> ContainerModel {
        ContainerModel {
            kind,
            bbox,
            is_image_cover_clip: false,
            container_location: None,
            child_texts: Vec::new(),
        }
    }

    fn assert_box(actual: Box2D, expected: Box2D) {
        for (a, e) in [
            (actual.x0, expected.x0),
            (actual.y0, expected.y0),
            (actual.x1, expected.x1),
            (actual.y1, expected.y1),
        ] {
            assert!(
                (a - e).abs() < 1e-9,
                "expected {expected:?}, got {actual:?}"
            );
        }
    }

    #[test]
    fn reverse_walk_inner_clip_sees_full_box_and_outer_block_sees_visible_part() {
        // Outer block 0..200, inner clip 10..60; text 10..150 overflows the clip only.
        let mut cs = vec![
            container(
                ContainerKind::HardBlock,
                Box2D::from_xywh(0.0, 0.0, 200.0, 100.0),
            ),
            container(
                ContainerKind::Clip,
                Box2D::from_xywh(10.0, 10.0, 50.0, 20.0),
            ),
        ];
        let cap = Box2D::from_xywh(10.0, 15.0, 140.0, 10.0);
        register_text_in_containers(&mut cs, &[0, 1], 7, cap);

        assert_eq!(cs[1].child_texts.len(), 1);
        assert_eq!(cs[1].child_texts[0].text_idx, 7);
        assert_box(cs[1].child_texts[0].effective_cap_bbox, cap);

        assert_eq!(cs[0].child_texts.len(), 1);
        let outer = cs[0].child_texts[0].effective_cap_bbox;
        assert_box(outer, Box2D::from_xywh(10.0, 15.0, 50.0, 10.0));
        assert_eq!(outer.max_overflow_against(&cs[0].bbox).0, 0.0);
    }

    #[test]
    fn reverse_walk_omits_fully_clipped_text_from_ancestors() {
        let mut cs = vec![
            container(
                ContainerKind::HardBlock,
                Box2D::from_xywh(0.0, 0.0, 200.0, 100.0),
            ),
            container(
                ContainerKind::Clip,
                Box2D::from_xywh(10.0, 10.0, 50.0, 20.0),
            ),
        ];
        // Text entirely below the clip window.
        let cap = Box2D::from_xywh(10.0, 50.0, 40.0, 10.0);
        register_text_in_containers(&mut cs, &[0, 1], 0, cap);

        assert_eq!(cs[1].child_texts.len(), 1);
        assert_box(cs[1].child_texts[0].effective_cap_bbox, cap);
        assert!(cs[0].child_texts.is_empty());
    }

    #[test]
    fn reverse_walk_keeps_visible_overflow_of_protruding_inner_clip() {
        // Inner clip 150..250 sticks out of the outer block 0..200; text 150..300.
        let mut cs = vec![
            container(
                ContainerKind::HardBlock,
                Box2D::from_xywh(0.0, 0.0, 200.0, 100.0),
            ),
            container(
                ContainerKind::Clip,
                Box2D::from_xywh(150.0, 10.0, 100.0, 20.0),
            ),
        ];
        let cap = Box2D::from_xywh(150.0, 15.0, 150.0, 10.0);
        register_text_in_containers(&mut cs, &[0, 1], 0, cap);

        assert_box(cs[1].child_texts[0].effective_cap_bbox, cap);
        let outer = cs[0].child_texts[0].effective_cap_bbox;
        assert_box(outer, Box2D::from_xywh(150.0, 15.0, 100.0, 10.0));
        let (overflow, _) = outer.max_overflow_against(&cs[0].bbox);
        assert!((overflow - 50.0).abs() < 1e-9, "overflow {overflow}");
    }

    #[test]
    fn reverse_walk_without_clip_keeps_full_box_for_all_blocks() {
        let mut cs = vec![
            container(
                ContainerKind::HardBlock,
                Box2D::from_xywh(0.0, 0.0, 200.0, 100.0),
            ),
            container(
                ContainerKind::RectGroup,
                Box2D::from_xywh(10.0, 10.0, 50.0, 20.0),
            ),
        ];
        let cap = Box2D::from_xywh(10.0, 15.0, 240.0, 10.0);
        register_text_in_containers(&mut cs, &[0, 1], 0, cap);

        assert_box(cs[0].child_texts[0].effective_cap_bbox, cap);
        assert_box(cs[1].child_texts[0].effective_cap_bbox, cap);
    }

    #[test]
    fn reverse_walk_outer_clip_does_not_shorten_inner_block_overflow() {
        // Outer clip 0..100 around an inner block 0..50; text 0..150 overflows both.
        let mut cs = vec![
            container(
                ContainerKind::Clip,
                Box2D::from_xywh(0.0, 0.0, 100.0, 100.0),
            ),
            container(
                ContainerKind::HardBlock,
                Box2D::from_xywh(0.0, 0.0, 50.0, 50.0),
            ),
        ];
        let cap = Box2D::from_xywh(0.0, 10.0, 150.0, 10.0);
        register_text_in_containers(&mut cs, &[0, 1], 0, cap);

        assert_box(cs[1].child_texts[0].effective_cap_bbox, cap);
        assert_box(cs[0].child_texts[0].effective_cap_bbox, cap);
    }

    #[test]
    fn reverse_walk_ignores_image_cover_clips_and_keeps_degenerate_boxes() {
        let mut cover = container(ContainerKind::Clip, Box2D::from_xywh(0.0, 0.0, 10.0, 10.0));
        cover.is_image_cover_clip = true;
        let mut cs = vec![
            container(
                ContainerKind::HardBlock,
                Box2D::from_xywh(0.0, 0.0, 200.0, 100.0),
            ),
            cover,
        ];
        let cap = Box2D::from_xywh(0.0, 0.0, 100.0, 5.0);
        register_text_in_containers(&mut cs, &[0, 1], 0, cap);
        assert_box(cs[0].child_texts[0].effective_cap_bbox, cap);

        // Zero-height cap box fully inside a real clip still reaches the outer block.
        let mut cs = vec![
            container(
                ContainerKind::HardBlock,
                Box2D::from_xywh(0.0, 0.0, 200.0, 100.0),
            ),
            container(ContainerKind::Clip, Box2D::from_xywh(0.0, 0.0, 100.0, 50.0)),
        ];
        let flat = Box2D::from_xywh(10.0, 20.0, 30.0, 0.0);
        register_text_in_containers(&mut cs, &[0, 1], 0, flat);
        assert_eq!(cs[0].child_texts.len(), 1);
        assert_box(cs[0].child_texts[0].effective_cap_bbox, flat);
    }

    #[test]
    fn artifact_depths_stay_balanced_for_nested_kinds() {
        let mut d = ArtifactDepths::default();
        d.enter(ArtifactKind::Background);
        d.enter(ArtifactKind::Watermark);
        d.enter(ArtifactKind::Other);
        assert_eq!(
            (d.any, d.background, d.watermark, d.header_or_footer),
            (3, 1, 1, 0)
        );
        d.leave(ArtifactKind::Other);
        d.leave(ArtifactKind::Watermark);
        assert_eq!((d.any, d.background, d.watermark), (1, 1, 0));
        d.enter(ArtifactKind::Footer);
        d.enter(ArtifactKind::Header);
        assert_eq!(d.header_or_footer, 2);
        d.leave(ArtifactKind::Header);
        d.leave(ArtifactKind::Footer);
        d.leave(ArtifactKind::Background);
        // Unbalanced extra leave must not underflow.
        d.leave(ArtifactKind::Background);
        assert_eq!(
            (d.any, d.background, d.watermark, d.header_or_footer),
            (0, 0, 0, 0)
        );
    }

    /// End-to-end checks against real Typst 0.15.1 layouts (embedded fonts only).
    #[cfg(feature = "embedded-fonts")]
    mod compiled {
        use std::sync::{Arc, LazyLock};

        use typst_kit::fonts::FontStore;

        use super::super::*;
        use super::assert_box;
        use crate::world::{FontConfig, WorldOptions, build_font_store};

        static FONTS: LazyLock<Arc<FontStore>> = LazyLock::new(|| {
            Arc::new(build_font_store(&FontConfig {
                font_paths: vec![],
                ignore_system_fonts: true,
                ignore_embedded_fonts: false,
            }))
        });

        fn extract(source: &str) -> Vec<PageModel> {
            let dir = tempfile::tempdir().expect("tempdir");
            let path = dir.path().join("main.typ");
            std::fs::write(&path, source).expect("write main.typ");
            let opts = WorldOptions {
                root: None,
                package_path: None,
                package_cache_path: None,
                offline: true,
                sys_inputs: vec![],
                creation_timestamp: Some(1_797_000_000),
                features: vec![],
            };
            let world = LensWorld::new(&path, &opts, Arc::clone(&FONTS)).expect("world");
            let doc = typst::compile::<PagedDocument>(&world)
                .output
                .unwrap_or_else(|e| panic!("compile failed: {e:?}"));
            extract_document(&world, &doc)
        }

        fn run<'a>(page: &'a PageModel, needle: &str) -> &'a TextRun {
            page.texts
                .iter()
                .find(|t| t.text.contains(needle))
                .unwrap_or_else(|| panic!("no text run containing `{needle}`"))
        }

        fn idx_of(page: &PageModel, needle: &str) -> usize {
            page.texts
                .iter()
                .position(|t| t.text.contains(needle))
                .unwrap_or_else(|| panic!("no text run containing `{needle}`"))
        }

        #[test]
        fn page_marginals_and_artifacts_are_tagged_by_artifact_kind() {
            let pages = extract(
                r#"#set page(
  width: 300pt, height: 300pt,
  background: text(size: 30pt)[Backdrop],
  header: [Headline],
  footer: [Footline],
  foreground: [Overlay],
)
Bodytext
#pdf.artifact(kind: "watermark")[Stamp]
#pdf.artifact[Ornament]
#pdf.artifact(kind: "background")[Plate]
"#,
            );
            assert_eq!(pages.len(), 1);
            let p = &pages[0];

            let bg = run(p, "Backdrop").flags;
            assert!(bg.in_background && bg.in_artifact, "{bg:?}");
            assert!(!bg.in_watermark && !bg.in_header_or_footer, "{bg:?}");

            for needle in ["Headline", "Footline"] {
                let f = run(p, needle).flags;
                assert!(f.in_header_or_footer && f.in_artifact, "{needle}: {f:?}");
                assert!(!f.in_background && !f.in_watermark, "{needle}: {f:?}");
            }

            let wm = run(p, "Stamp").flags;
            assert!(wm.in_watermark && wm.in_artifact, "{wm:?}");
            assert!(!wm.in_background && !wm.in_header_or_footer, "{wm:?}");

            let other = run(p, "Ornament").flags;
            assert!(other.in_artifact, "{other:?}");
            assert!(!other.in_background && !other.in_watermark && !other.in_header_or_footer);

            let plate = run(p, "Plate").flags;
            assert!(plate.in_background && plate.in_artifact, "{plate:?}");

            // Typst 0.15.1 does not wrap `page.foreground` in an `ArtifactElem` (R0-M4).
            let fg = run(p, "Overlay").flags;
            assert!(
                !fg.in_artifact && !fg.in_background && !fg.in_watermark,
                "{fg:?}"
            );

            // Artifact state is closed again for body text after the artifacts.
            let body = run(p, "Bodytext").flags;
            assert!(!body.in_artifact && !body.in_background && !body.in_header_or_footer);
        }

        #[test]
        fn full_page_foreground_block_is_not_background() {
            let pages = extract(
                r#"#set page(width: 200pt, height: 200pt, margin: 0pt)
#block(width: 100%, height: 100%, fill: luma(240))[Fullpage]
"#,
            );
            let f = run(&pages[0], "Fullpage").flags;
            assert!(!f.in_background && !f.in_artifact, "{f:?}");
            assert!(!f.in_watermark && !f.in_header_or_footer, "{f:?}");
        }

        #[test]
        fn artifact_state_does_not_leak_into_following_pages() {
            let pages = extract(
                r#"#set page(width: 200pt, height: 200pt, header: [Head])
First
#pagebreak()
Second
"#,
            );
            assert_eq!(pages.len(), 2);
            for (p, needle) in pages.iter().zip(["First", "Second"]) {
                let f = run(p, needle).flags;
                assert!(!f.in_artifact && !f.in_header_or_footer, "{needle}: {f:?}");
                let h = run(p, "Head").flags;
                assert!(h.in_header_or_footer && h.in_artifact, "{h:?}");
            }
        }

        #[test]
        fn font_size_reflects_scale_and_ignores_rotation() {
            let pages = extract(
                r#"#set page(width: 400pt, height: 400pt)
#scale(50%)[#text(size: 20pt)[Halfsize]]
#rotate(-90deg)[#text(size: 10pt)[Turned]]
#scale(130%)[#text(size: 10pt)[Grown]]
#text(size: 11pt)[Plain]
"#,
            );
            let p = &pages[0];
            let cases = [
                ("Halfsize", 10.0),
                ("Turned", 10.0),
                ("Grown", 13.0),
                ("Plain", 11.0),
            ];
            for (needle, expected) in cases {
                let size = run(p, needle).font_size_pt;
                assert!((size - expected).abs() < 1e-6, "{needle}: {size}");
            }
            assert!(run(p, "Turned").flags.rotated_or_skewed);
        }

        #[test]
        fn nested_clip_limits_outer_block_child_box() {
            let pages = extract(
                r#"#set page(width: 400pt, height: 400pt)
#block(width: 200pt, height: 100pt, stroke: 1pt)[
  #block(width: 60pt, height: 30pt, clip: true)[#text(size: 20pt)[WWWWWWWWWWWW]]
]
#block(width: 100pt, height: 50pt, stroke: 1pt)[#text(size: 20pt)[MMMMMMMMMMMM]]
"#,
            );
            let p = &pages[0];

            let clipped = idx_of(p, "WWWW");
            let clip = p
                .containers
                .iter()
                .find(|c| c.kind == ContainerKind::Clip)
                .expect("clip container");
            let in_clip = clip
                .child_texts
                .iter()
                .find(|c| c.text_idx == clipped)
                .expect("clipped run in clip");
            // The clip itself sees the unclipped run, which overflows it.
            assert_box(in_clip.effective_cap_bbox, p.texts[clipped].cap_bbox);
            assert!(
                in_clip
                    .effective_cap_bbox
                    .max_overflow_against(&clip.bbox)
                    .0
                    > 50.0
            );

            // Every ancestor block only sees the visible part, clamped to the clip.
            let ancestors: Vec<_> = p
                .containers
                .iter()
                .filter(|c| c.kind != ContainerKind::Clip)
                .filter_map(|c| {
                    c.child_texts
                        .iter()
                        .find(|ch| ch.text_idx == clipped)
                        .map(|ch| (c, ch))
                })
                .collect();
            assert!(!ancestors.is_empty(), "outer block must contain the run");
            for (c, ch) in ancestors {
                let eff = ch.effective_cap_bbox;
                assert!(
                    eff.x1 <= clip.bbox.x1 + 1e-9,
                    "{eff:?} vs clip {:?}",
                    clip.bbox
                );
                assert!(
                    eff.max_overflow_against(&c.bbox).0 <= 1e-9,
                    "{eff:?} in {:?}",
                    c.bbox
                );
            }

            // Without a clip, the outer block still sees the full overflowing run.
            let free = idx_of(p, "MMMM");
            let overflowing = p.containers.iter().any(|c| {
                c.child_texts.iter().any(|ch| {
                    ch.text_idx == free
                        && ch.effective_cap_bbox.max_overflow_against(&c.bbox).0 > 50.0
                })
            });
            assert!(overflowing, "unclipped overflow must stay visible");
        }
    }
}
