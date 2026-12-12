use serde_json::json;

use crate::config::TextOverlapConfig;
use crate::model::{
    Box2D, Diagnostic, FillKind, PageModel, RuleId, Severity, SourceLocation, SpanOrigin, TextRun,
    truncate_text,
};
use crate::rules::RuleRunResult;

/// Maximum number of **unsuppressed** overlap diagnostics reported per page.
const MAX_REPORTED_OVERLAPS_PER_PAGE: usize = 50;
/// Maximum number of confirmed collisions (suppressed and unsuppressed) evaluated per page.
const MAX_CANDIDATE_OVERLAPS_PER_PAGE: usize = 2_000;
/// Maximum number of sweep-line pair comparisons per page (guards pathological same-y pages).
const MAX_PAIR_CHECKS_PER_PAGE: usize = 50_000;

/// Returns `true` if a text run must never take part in collision detection.
///
/// Header/footer artifacts and generic artifacts are deliberately **not** skipped: collisions
/// inside `page(header: ..)` / `page(footer: ..)` and full-page foreground blocks are real
/// layout bugs. Only real page backgrounds, explicit watermark artifacts, equations, rotated or
/// skewed text, and low-opacity decorative text are excluded.
fn is_excluded(t: &TextRun) -> bool {
    t.visible_bbox.is_none()
        || t.flags.in_equation
        || t.flags.in_background
        || t.flags.in_watermark
        || t.flags.rotated_or_skewed
        || matches!(t.fill, FillKind::Solid(c) if c.a < 0.25)
}

/// Detects colliding visible text runs on one page.
///
/// `is_suppressed` is applied to every confirmed collision before the per-page reporting limit,
/// so suppressed collisions never consume the `MAX_REPORTED_OVERLAPS_PER_PAGE` budget. They are
/// counted in `result.suppressed_in_rule` instead. Hitting any safety cap sets
/// `result.truncated` and appends an explanatory entry to `result.truncation_notes`.
pub fn check(
    page: &PageModel,
    severity: Severity,
    cfg: &TextOverlapConfig,
    is_suppressed: &dyn Fn(&Diagnostic) -> bool,
    result: &mut RuleRunResult,
) {
    // Collect eligible visible text runs with their clipped bounding boxes.
    let mut eligible: Vec<(usize, Box2D)> = page
        .texts
        .iter()
        .enumerate()
        .filter(|(_, t)| !is_excluded(t))
        .filter_map(|(idx, t)| t.visible_bbox.map(|vis| (idx, vis)))
        .collect();

    // Sort by top edge (y0), then left edge (x0), then index for a deterministic y-sorted sweep.
    eligible.sort_by(|a, b| {
        a.1.y0
            .total_cmp(&b.1.y0)
            .then_with(|| a.1.x0.total_cmp(&b.1.x0))
            .then_with(|| a.0.cmp(&b.0))
    });

    let page_no = page.page_number;
    let rule = RuleId::LayoutTextOverlap.as_str();
    let mut reported = 0usize;
    let mut candidates = 0usize;
    let mut pair_checks = 0usize;
    let min_x_abs = 3.0_f64.max(cfg.min_overlap_pt);

    for i in 0..eligible.len() {
        let (idx_a, bb_a) = eligible[i];
        let a = &page.texts[idx_a];

        for &(idx_b, bb_b) in &eligible[(i + 1)..] {
            // Sweep-line early exit: every subsequent item starts at or below a's bottom edge.
            if bb_b.y0 >= bb_a.y1 {
                break;
            }

            if pair_checks >= MAX_PAIR_CHECKS_PER_PAGE {
                truncate(
                    result,
                    format!(
                        "page {page_no}: {rule} reached the {MAX_PAIR_CHECKS_PER_PAGE} pair comparisons limit; remaining text pairs on this page were not checked"
                    ),
                );
                return;
            }
            pair_checks += 1;

            let Some(inter) = bb_a.intersect(&bb_b) else {
                continue;
            };
            let iw = inter.width();
            let ih = inter.height();
            if iw < cfg.min_overlap_pt || ih < cfg.min_overlap_pt {
                continue;
            }

            let min_h = bb_a.height().min(bb_b.height());
            let min_w = bb_a.width().min(bb_b.width());
            let y_ratio = if min_h > 0.0 { ih / min_h } else { 0.0 };
            let x_ratio = if min_w > 0.0 { iw / min_w } else { 0.0 };

            if y_ratio < cfg.min_vertical_ratio || (iw < min_x_abs && x_ratio < 0.35) {
                continue;
            }

            // Confirmed collision.
            if candidates >= MAX_CANDIDATE_OVERLAPS_PER_PAGE {
                truncate(
                    result,
                    format!(
                        "page {page_no}: {rule} reached the {MAX_CANDIDATE_OVERLAPS_PER_PAGE} candidate collisions limit (including suppressed ones); remaining text pairs on this page were not checked"
                    ),
                );
                return;
            }
            candidates += 1;

            let b = &page.texts[idx_b];
            let diag = build_diagnostic(page_no, severity, a, b, iw, ih, y_ratio);
            if is_suppressed(&diag) {
                result.suppressed_in_rule += 1;
                continue;
            }

            if reported >= MAX_REPORTED_OVERLAPS_PER_PAGE {
                truncate(
                    result,
                    format!(
                        "page {page_no}: {rule} reached the {MAX_REPORTED_OVERLAPS_PER_PAGE} reported diagnostics limit; additional collisions on this page were not checked"
                    ),
                );
                return;
            }
            result.diagnostics.push(diag);
            reported += 1;
        }
    }
}

fn truncate(result: &mut RuleRunResult, note: String) {
    result.truncated = true;
    result.truncation_notes.push(note);
}

fn build_diagnostic(
    page_no: usize,
    severity: Severity,
    a: &TextRun,
    b: &TextRun,
    iw: f64,
    ih: f64,
    y_ratio: f64,
) -> Diagnostic {
    let (location, secondary) = split_locations(a, b);
    let message = format!(
        "text overlaps by {iw:.1}×{ih:.1}pt ({:?} and {:?})",
        truncate_text(&a.text, 24),
        truncate_text(&b.text, 24)
    );
    let mut notes = vec![format!("page: {page_no}")];
    let mut related_locations = Vec::new();
    if let Some((loc, other)) = secondary {
        notes.push(format!(
            "overlaps with {}:{} ({:?})",
            loc.file,
            loc.line,
            truncate_text(&other.text, 24)
        ));
        related_locations.push(loc);
    }
    Diagnostic {
        rule: RuleId::LayoutTextOverlap,
        severity,
        page: page_no,
        message,
        location,
        related_locations,
        notes,
        hint: Some(
            "Widen the overflowing column/container, add vertical spacing, or clip intentionally truncated text."
                .into(),
        ),
        metrics: json!({
            "overlap_width_pt": round1(iw),
            "overlap_height_pt": round1(ih),
            "vertical_ratio": round2(y_ratio),
        }),
    }
}

/// Picks the primary location (preferring `Project` spans, then `a`) and returns the other
/// run's location as secondary when both exist and point at different source spans.
fn split_locations<'t>(
    a: &'t TextRun,
    b: &'t TextRun,
) -> (
    Option<SourceLocation>,
    Option<(SourceLocation, &'t TextRun)>,
) {
    let primary_is_b = match (&a.location, &b.location) {
        (Some(la), Some(lb)) => {
            la.origin != SpanOrigin::Project && lb.origin == SpanOrigin::Project
        }
        (None, Some(_)) => true,
        _ => false,
    };
    let (primary_run, other_run) = if primary_is_b { (b, a) } else { (a, b) };
    let primary = primary_run.location.clone();
    let secondary = match (&primary, &other_run.location) {
        (Some(p), Some(o)) if !same_span(p, o) => Some((o.clone(), other_run)),
        _ => None,
    };
    (primary, secondary)
}

fn same_span(a: &SourceLocation, b: &SourceLocation) -> bool {
    a.file_id_key == b.file_id_key && a.byte_range == b.byte_range
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Rgba, TextFlags, stable_file_key};

    fn mk_run(x: f64, y: f64, w: f64, h: f64, text: &str, flags: TextFlags) -> TextRun {
        let bb = Box2D::from_xywh(x, y, w, h);
        TextRun {
            ink_bbox: bb,
            cap_bbox: bb,
            visible_bbox: Some(bb),
            text: text.into(),
            font_family: "Test".into(),
            font_size_pt: 10.0,
            is_bold: false,
            fill: FillKind::Solid(Rgba::BLACK),
            flags,
            raw_block_id: None,
            layer_snapshot_len: 0,
            location: None,
        }
    }

    fn mk_loc(file: &str, line: usize, origin: SpanOrigin) -> SourceLocation {
        SourceLocation {
            file: file.into(),
            file_id_key: stable_file_key(file),
            line,
            column: 1,
            byte_range: (line * 100)..(line * 100 + 10),
            origin,
        }
    }

    fn mk_page(texts: Vec<TextRun>) -> PageModel {
        PageModel {
            page_number: 1,
            page_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            bleed_rect: Box2D::from_xywh(0.0, 0.0, 595.0, 842.0),
            missing_glyphs: vec![],
            texts,
            containers: vec![],
            paint_layers: vec![],
        }
    }

    fn run_with(page: &PageModel, is_suppressed: &dyn Fn(&Diagnostic) -> bool) -> RuleRunResult {
        let mut result = RuleRunResult::default();
        check(
            page,
            Severity::Error,
            &TextOverlapConfig::default(),
            is_suppressed,
            &mut result,
        );
        result
    }

    fn run(page: &PageModel) -> RuleRunResult {
        run_with(page, &|_| false)
    }

    /// One clearly colliding pair (50×8pt overlap) at vertical offset `y`.
    fn colliding_pair(y: f64, label: &str, flags: TextFlags) -> [TextRun; 2] {
        [
            mk_run(10.0, y, 90.0, 10.0, &format!("{label}-a"), flags),
            mk_run(50.0, y + 2.0, 90.0, 10.0, &format!("{label}-b"), flags),
        ]
    }

    fn pairs(count: usize, label: impl Fn(usize) -> String) -> Vec<TextRun> {
        (0..count)
            .flat_map(|k| colliding_pair(20.0 * k as f64, &label(k), TextFlags::default()))
            .collect()
    }

    #[test]
    fn sweep_line_catches_real_overlap_and_skips_equations() {
        let eq = TextFlags {
            in_equation: true,
            ..Default::default()
        };
        let page = mk_page(vec![
            // Separated line
            mk_run(10.0, 10.0, 80.0, 10.0, "Normal line", TextFlags::default()),
            // Real collision (50x8pt overlap)
            mk_run(
                10.0,
                40.0,
                90.0,
                10.0,
                "Superlongword",
                TextFlags::default(),
            ),
            mk_run(
                50.0,
                42.0,
                90.0,
                10.0,
                "Neighbor cell",
                TextFlags::default(),
            ),
            // Equation overlap (must be ignored)
            mk_run(10.0, 80.0, 40.0, 12.0, "a", eq),
            mk_run(15.0, 82.0, 40.0, 12.0, "b", eq),
        ]);
        let result = run(&page);
        assert_eq!(result.diagnostics.len(), 1);
        assert_eq!(result.diagnostics[0].metrics["overlap_width_pt"], 50.0);
        assert_eq!(result.diagnostics[0].metrics["overlap_height_pt"], 8.0);
        assert!(!result.truncated);
        assert_eq!(result.suppressed_in_rule, 0);
    }

    #[test]
    fn reports_collisions_in_header_and_footer_artifacts() {
        let hf = TextFlags {
            in_artifact: true,
            in_header_or_footer: true,
            ..Default::default()
        };
        let generic_artifact = TextFlags {
            in_artifact: true,
            ..Default::default()
        };
        let mut texts = Vec::new();
        texts.extend(colliding_pair(10.0, "header", hf));
        texts.extend(colliding_pair(800.0, "footer", hf));
        texts.extend(colliding_pair(400.0, "foreground", generic_artifact));
        let result = run(&mk_page(texts));
        assert_eq!(result.diagnostics.len(), 3, "{:#?}", result.diagnostics);
    }

    #[test]
    fn skips_background_and_watermark_even_when_opaque_and_unrotated() {
        let bg = TextFlags {
            in_artifact: true,
            in_background: true,
            ..Default::default()
        };
        let wm = TextFlags {
            in_artifact: true,
            in_watermark: true,
            ..Default::default()
        };
        // Opaque (alpha = 1.0), unrotated background/watermark text over normal body text.
        let page = mk_page(vec![
            mk_run(10.0, 100.0, 200.0, 40.0, "BACKGROUND", bg),
            mk_run(
                20.0,
                110.0,
                90.0,
                10.0,
                "Body text one",
                TextFlags::default(),
            ),
            mk_run(10.0, 300.0, 200.0, 40.0, "WATERMARK", wm),
            mk_run(
                20.0,
                310.0,
                90.0,
                10.0,
                "Body text two",
                TextFlags::default(),
            ),
        ]);
        let result = run(&page);
        assert!(result.diagnostics.is_empty(), "{:#?}", result.diagnostics);

        // Low-opacity and rotated decorative text is skipped as well.
        let mut faint = mk_run(10.0, 500.0, 200.0, 40.0, "faint", TextFlags::default());
        faint.fill = FillKind::Solid(Rgba::new(0.0, 0.0, 0.0, 0.2));
        let rotated = mk_run(
            10.0,
            600.0,
            200.0,
            40.0,
            "rotated",
            TextFlags {
                rotated_or_skewed: true,
                ..Default::default()
            },
        );
        let page2 = mk_page(vec![
            faint,
            mk_run(20.0, 510.0, 90.0, 10.0, "Body three", TextFlags::default()),
            rotated,
            mk_run(20.0, 610.0, 90.0, 10.0, "Body four", TextFlags::default()),
        ]);
        assert!(run(&page2).diagnostics.is_empty());
    }

    #[test]
    fn related_locations_contain_secondary_run() {
        let [mut a, mut b] = colliding_pair(40.0, "pair", TextFlags::default());
        let loc_a = mk_loc("main.typ", 3, SpanOrigin::Project);
        let loc_b = mk_loc("main.typ", 7, SpanOrigin::Project);
        a.location = Some(loc_a.clone());
        b.location = Some(loc_b.clone());
        let result = run(&mk_page(vec![a.clone(), b.clone()]));
        assert_eq!(result.diagnostics.len(), 1);
        let d = &result.diagnostics[0];
        assert_eq!(d.location.as_ref(), Some(&loc_a));
        assert_eq!(d.related_locations, vec![loc_b.clone()]);

        // Package primary is replaced by the Project span; the package span becomes related.
        let pkg = mk_loc("@preview/pkg:1.0.0/lib.typ", 12, SpanOrigin::Package);
        a.location = Some(pkg.clone());
        let result = run(&mk_page(vec![a.clone(), b.clone()]));
        let d = &result.diagnostics[0];
        assert_eq!(d.location.as_ref(), Some(&loc_b));
        assert_eq!(d.related_locations, vec![pkg]);

        // Identical spans (e.g. a single `#place` producing both runs) yield no related location.
        a.location = Some(loc_b.clone());
        let result = run(&mk_page(vec![a.clone(), b.clone()]));
        assert!(result.diagnostics[0].related_locations.is_empty());

        // Only one side located -> no related location.
        a.location = None;
        let result = run(&mk_page(vec![a, b]));
        assert_eq!(result.diagnostics[0].location.as_ref(), Some(&loc_b));
        assert!(result.diagnostics[0].related_locations.is_empty());
    }

    #[test]
    fn limit_counts_only_unsuppressed_diagnostics() {
        let mut texts = pairs(55, |k| format!("sup{k}"));
        texts.extend(colliding_pair(20.0 * 60.0, "real", TextFlags::default()));
        let is_suppressed = |d: &Diagnostic| d.message.contains("\"sup");
        let result = run_with(&mk_page(texts), &is_suppressed);
        assert_eq!(result.suppressed_in_rule, 55);
        assert_eq!(result.diagnostics.len(), 1);
        assert!(result.diagnostics[0].message.contains("real-a"));
        assert!(!result.truncated);
        assert!(result.truncation_notes.is_empty());
    }

    #[test]
    fn exactly_fifty_unsuppressed_overlaps_are_not_truncated() {
        let result = run(&mk_page(pairs(50, |k| format!("p{k}"))));
        assert_eq!(result.diagnostics.len(), 50);
        assert!(!result.truncated);
        assert!(result.truncation_notes.is_empty());
    }

    #[test]
    fn more_than_fifty_unsuppressed_overlaps_are_truncated() {
        let result = run(&mk_page(pairs(51, |k| format!("p{k}"))));
        assert_eq!(result.diagnostics.len(), MAX_REPORTED_OVERLAPS_PER_PAGE);
        assert!(result.truncated);
        assert_eq!(
            result.truncation_notes,
            vec![
                "page 1: layout/text-overlap reached the 50 reported diagnostics limit; additional collisions on this page were not checked"
                    .to_string()
            ]
        );
    }

    #[test]
    fn candidate_cap_counts_suppressed_collisions_and_truncates() {
        // 64 fully stacked runs -> 64 * 63 / 2 = 2016 collisions (> 2000), 2016 pair checks.
        let texts: Vec<TextRun> = (0..64)
            .map(|k| {
                mk_run(
                    10.0,
                    10.0,
                    90.0,
                    10.0,
                    &format!("s{k}"),
                    TextFlags::default(),
                )
            })
            .collect();
        let result = run_with(&mk_page(texts), &|_| true);
        assert!(result.diagnostics.is_empty());
        assert_eq!(result.suppressed_in_rule, MAX_CANDIDATE_OVERLAPS_PER_PAGE);
        assert!(result.truncated);
        assert_eq!(result.truncation_notes.len(), 1);
        let note = &result.truncation_notes[0];
        assert!(note.starts_with("page 1: layout/text-overlap"), "{note}");
        assert!(note.contains("2000 candidate collisions limit"), "{note}");
    }

    #[test]
    fn pair_check_cap_truncates_pathological_same_y_pages() {
        // 320 non-colliding runs on the same line -> 320 * 319 / 2 = 51040 comparisons (> 50000).
        let texts: Vec<TextRun> = (0..320)
            .map(|k| {
                mk_run(
                    k as f64 * 2.0,
                    10.0,
                    1.0,
                    10.0,
                    &format!("w{k}"),
                    TextFlags::default(),
                )
            })
            .collect();
        let result = run(&mk_page(texts));
        assert!(result.diagnostics.is_empty());
        assert!(result.truncated);
        assert_eq!(result.truncation_notes.len(), 1);
        let note = &result.truncation_notes[0];
        assert!(note.starts_with("page 1: layout/text-overlap"), "{note}");
        assert!(note.contains("50000 pair comparisons limit"), "{note}");
    }
}
