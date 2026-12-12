use std::collections::HashMap;
use std::fmt;
use std::ops::Range;
use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Stable identifiers for all v0.1 preflight rules.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum RuleId {
    #[serde(rename = "glyph/missing")]
    GlyphMissing,
    #[serde(rename = "layout/clipped-overflow")]
    LayoutClippedOverflow,
    #[serde(rename = "layout/box-overflow")]
    LayoutBoxOverflow,
    #[serde(rename = "layout/page-overflow")]
    LayoutPageOverflow,
    #[serde(rename = "layout/text-overlap")]
    LayoutTextOverlap,
    #[serde(rename = "a11y/contrast")]
    A11yContrast,
}

impl RuleId {
    pub const ALL: [RuleId; 6] = [
        RuleId::GlyphMissing,
        RuleId::LayoutClippedOverflow,
        RuleId::LayoutBoxOverflow,
        RuleId::LayoutPageOverflow,
        RuleId::LayoutTextOverlap,
        RuleId::A11yContrast,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            RuleId::GlyphMissing => "glyph/missing",
            RuleId::LayoutClippedOverflow => "layout/clipped-overflow",
            RuleId::LayoutBoxOverflow => "layout/box-overflow",
            RuleId::LayoutPageOverflow => "layout/page-overflow",
            RuleId::LayoutTextOverlap => "layout/text-overlap",
            RuleId::A11yContrast => "a11y/contrast",
        }
    }

    pub const fn default_severity(self) -> Severity {
        match self {
            RuleId::A11yContrast => Severity::Warn,
            _ => Severity::Error,
        }
    }
}

impl fmt::Display for RuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RuleId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "glyph/missing" => Ok(RuleId::GlyphMissing),
            "layout/clipped-overflow" => Ok(RuleId::LayoutClippedOverflow),
            "layout/box-overflow" => Ok(RuleId::LayoutBoxOverflow),
            "layout/page-overflow" => Ok(RuleId::LayoutPageOverflow),
            "layout/text-overlap" => Ok(RuleId::LayoutTextOverlap),
            "a11y/contrast" => Ok(RuleId::A11yContrast),
            other => Err(format!(
                "unknown rule `{other}` (run `typst-lens rules` to list valid rule IDs)"
            )),
        }
    }
}

/// Configured severity of a rule.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Off,
    Warn,
    Error,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Severity::Off => "off",
            Severity::Warn => "warn",
            Severity::Error => "error",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Severity {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "error" | "deny" => Ok(Severity::Error),
            "warn" | "warning" => Ok(Severity::Warn),
            "off" | "allow" | "ignore" => Ok(Severity::Off),
            other => Err(format!(
                "invalid severity `{other}` (expected `error`, `warn`, or `off`)"
            )),
        }
    }
}

/// Overflow direction relative to a bounding box.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Left,
    Right,
    Top,
    Bottom,
}

impl Direction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Direction::Left => "left",
            Direction::Right => "right",
            Direction::Top => "top",
            Direction::Bottom => "bottom",
        }
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Axis-aligned bounding box in page coordinates (`pt`, Y-down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box2D {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Box2D {
    pub fn from_xywh(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            x0: x.min(x + w),
            y0: y.min(y + h),
            x1: x.max(x + w),
            y1: y.max(y + h),
        }
    }

    pub fn is_finite(&self) -> bool {
        self.x0.is_finite() && self.y0.is_finite() && self.x1.is_finite() && self.y1.is_finite()
    }

    pub fn width(&self) -> f64 {
        (self.x1 - self.x0).max(0.0)
    }

    pub fn height(&self) -> f64 {
        (self.y1 - self.y0).max(0.0)
    }

    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let x0 = self.x0.max(other.x0);
        let y0 = self.y0.max(other.y0);
        let x1 = self.x1.min(other.x1);
        let y1 = self.y1.min(other.y1);
        if x1 > x0 && y1 > y0 {
            Some(Self { x0, y0, x1, y1 })
        } else {
            None
        }
    }

    /// Returns `(left, right, top, bottom)` overflow amounts in `pt` beyond `container`.
    pub fn overflow_against(&self, container: &Self) -> (f64, f64, f64, f64) {
        (
            (container.x0 - self.x0).max(0.0),
            (self.x1 - container.x1).max(0.0),
            (container.y0 - self.y0).max(0.0),
            (self.y1 - container.y1).max(0.0),
        )
    }

    /// Returns the largest overflow in `pt` and its primary direction.
    pub fn max_overflow_against(&self, container: &Self) -> (f64, Direction) {
        let (l, r, t, b) = self.overflow_against(container);
        let candidates = [
            (b, Direction::Bottom),
            (r, Direction::Right),
            (t, Direction::Top),
            (l, Direction::Left),
        ];
        let mut best = (0.0, Direction::Right);
        for (val, dir) in candidates {
            if val > best.0 {
                best = (val, dir);
            }
        }
        best
    }

    pub fn contains_point(&self, x: f64, y: f64) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    pub fn center(&self) -> (f64, f64) {
        ((self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5)
    }

    /// Shrinks the box inward by `margin_pt` on all four sides (clamped so `x0 <= x1`, `y0 <= y1`).
    pub fn inset(&self, margin_pt: f64) -> Self {
        let mid_x = (self.x0 + self.x1) * 0.5;
        let mid_y = (self.y0 + self.y1) * 0.5;
        Self {
            x0: (self.x0 + margin_pt).min(mid_x),
            y0: (self.y0 + margin_pt).min(mid_y),
            x1: (self.x1 - margin_pt).max(mid_x),
            y1: (self.y1 - margin_pt).max(mid_y),
        }
    }
}

/// sRGB color with alpha channel in `[0.0, 1.0]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Rgba {
    pub const WHITE: Rgba = Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    pub const BLACK: Rgba = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    pub fn new(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self {
            r: r.clamp(0.0, 1.0),
            g: g.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
            a: a.clamp(0.0, 1.0),
        }
    }

    /// Porter-Duff `source-over` compositing (`self` over `bg`).
    pub fn composite_over(self, bg: Rgba) -> Rgba {
        let out_a = self.a + bg.a * (1.0 - self.a);
        if out_a <= 1e-9 {
            return Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.0,
            };
        }
        Rgba {
            r: (self.r * self.a + bg.r * bg.a * (1.0 - self.a)) / out_a,
            g: (self.g * self.a + bg.g * bg.a * (1.0 - self.a)) / out_a,
            b: (self.b * self.a + bg.b * bg.a * (1.0 - self.a)) / out_a,
            a: out_a,
        }
    }

    /// WCAG 2.1 relative luminance in `[0.0, 1.0]`.
    pub fn rel_luminance(self) -> f64 {
        fn linearize(c: f64) -> f64 {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linearize(self.r) + 0.7152 * linearize(self.g) + 0.0722 * linearize(self.b)
    }

    pub fn quantized_rgb(self) -> (u8, u8, u8) {
        (
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        )
    }

    pub fn to_hex_rgb(self) -> String {
        let (r, g, b) = self.quantized_rgb();
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

/// WCAG 2.1 contrast ratio (`>= 1.0`, up to `21.0`).
pub fn wcag_contrast(fg: Rgba, bg: Rgba) -> f64 {
    let eff_fg = fg.composite_over(bg);
    let l1 = eff_fg.rel_luminance();
    let l2 = bg.rel_luminance();
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Whether a span originates from the user's project or an external Typst package.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpanOrigin {
    Project,
    Package,
}

/// Resolved source location decoupled from Typst `Span`/`FileId`.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SourceLocation {
    pub file: String,
    pub file_id_key: u64,
    pub line: usize,
    pub column: usize,
    pub byte_range: Range<usize>,
    pub origin: SpanOrigin,
}

/// Source text stored for pretty/short diagnostic rendering without Typst types.
#[derive(Debug, Clone)]
pub struct SourceFileEntry {
    pub name: String,
    pub content: String,
}

/// Lookup table from `SourceLocation::file_id_key` to file name and UTF-8 content.
#[derive(Debug, Default, Clone)]
pub struct SourceIndex {
    pub files: HashMap<u64, SourceFileEntry>,
}

impl SourceIndex {
    pub fn insert(&mut self, key: u64, name: String, content: String) {
        self.files.insert(key, SourceFileEntry { name, content });
    }

    pub fn get(&self, key: u64) -> Option<&SourceFileEntry> {
        self.files.get(&key)
    }
}

/// Deterministic 64-bit FNV-1a hash for mapping a file identifier string to `file_id_key`.
pub fn stable_file_key(s: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[derive(Debug, Clone)]
pub struct MissingGlyphItem {
    pub text: String,
    pub codepoints: Vec<String>,
    pub font_family: String,
    pub location: Option<SourceLocation>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FillKind {
    Solid(Rgba),
    NonSolid,
}

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub struct TextFlags {
    pub in_equation: bool,
    pub in_artifact: bool,
    pub in_background: bool,
    pub in_raw: bool,
    pub rotated_or_skewed: bool,
    /// Text inside a `pdf.artifact(kind: "watermark")` element.
    pub in_watermark: bool,
    /// Text inside a `pdf.artifact(kind: "header" | "footer")` element.
    pub in_header_or_footer: bool,
}

#[derive(Debug, Clone)]
pub struct TextRun {
    pub ink_bbox: Box2D,
    pub cap_bbox: Box2D,
    pub visible_bbox: Option<Box2D>,
    pub text: String,
    pub font_family: String,
    pub font_size_pt: f64,
    pub is_bold: bool,
    pub fill: FillKind,
    pub flags: TextFlags,
    pub raw_block_id: Option<usize>,
    pub layer_snapshot_len: usize,
    pub location: Option<SourceLocation>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ContainerKind {
    Clip,
    HardBlock,
    RectGroup,
}

impl ContainerKind {
    pub const fn label(self) -> &'static str {
        match self {
            ContainerKind::Clip => "clip",
            ContainerKind::HardBlock => "block",
            ContainerKind::RectGroup => "rect",
        }
    }
}

/// A text run registered as a child of a container.
///
/// `effective_cap_bbox` is the part of the run's cap box that is still visible after all clips
/// nested between the text and this container have been applied.
#[derive(Debug, Clone, Copy)]
pub struct ContainerChild {
    pub text_idx: usize,
    pub effective_cap_bbox: Box2D,
}

#[derive(Debug, Clone)]
pub struct ContainerModel {
    pub kind: ContainerKind,
    pub bbox: Box2D,
    pub is_image_cover_clip: bool,
    pub container_location: Option<SourceLocation>,
    pub child_texts: Vec<ContainerChild>,
}

#[derive(Debug, Clone, Copy)]
pub enum PaintLayer {
    Solid { bbox: Box2D, color: Rgba },
    Unclear { bbox: Box2D, reason: &'static str },
}

/// Complete Typst-independent representation of one laid-out page.
#[derive(Debug, Clone)]
pub struct PageModel {
    pub page_number: usize,
    pub page_rect: Box2D,
    pub bleed_rect: Box2D,
    pub missing_glyphs: Vec<MissingGlyphItem>,
    pub texts: Vec<TextRun>,
    pub containers: Vec<ContainerModel>,
    pub paint_layers: Vec<PaintLayer>,
}

/// Final diagnostic emitted by a rule.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub rule: RuleId,
    pub severity: Severity,
    pub page: usize,
    pub message: String,
    pub location: Option<SourceLocation>,
    /// Additional source locations involved in the finding (e.g. the other run of an overlap).
    pub related_locations: Vec<SourceLocation>,
    pub notes: Vec<String>,
    pub hint: Option<String>,
    pub metrics: serde_json::Value,
}

impl Diagnostic {
    /// Deterministic sort key: `(page, file, line, column, rule_id, message)`.
    pub fn sort_key(&self) -> (usize, &str, usize, usize, &str, &str) {
        match &self.location {
            Some(loc) => (
                self.page,
                loc.file.as_str(),
                loc.line,
                loc.column,
                self.rule.as_str(),
                self.message.as_str(),
            ),
            None => (
                self.page,
                "",
                0,
                0,
                self.rule.as_str(),
                self.message.as_str(),
            ),
        }
    }
}

/// Classification of a Typst compiler warning.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompilerWarningKind {
    UnknownFontFamily,
    Other,
}

/// Compiler warning surfaced by Typst during compilation.
#[derive(Debug, Clone, Serialize)]
pub struct CompilerWarning {
    pub message: String,
    pub kind: CompilerWarningKind,
    /// Font family name for [`CompilerWarningKind::UnknownFontFamily`] warnings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    pub location: Option<CompilerWarningLocation>,
    pub hints: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompilerWarningLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub origin: SpanOrigin,
}

/// Complete check result for a single Typst document.
#[derive(Debug, Clone)]
pub struct Report {
    pub input: String,
    /// Canonical Typst project root directory.
    pub root_dir: PathBuf,
    pub pages: usize,
    /// Number of pages actually checked after `--pages` and `[ignore].pages` filtering.
    pub checked_pages: usize,
    /// Total number of laid-out text runs across all extracted pages.
    pub total_text_runs: usize,
    /// Number of font warnings that indicate possible text loss.
    pub font_warnings: usize,
    /// Whether rule output was truncated by a safety cap.
    pub truncated: bool,
    /// Report-level notes (truncation, empty font paths, text-loss hints).
    pub notes: Vec<String>,
    pub ok: bool,
    pub errors: usize,
    pub warnings: usize,
    pub suppressed: usize,
    pub duration_ms: f64,
    pub compiler_warnings: Vec<CompilerWarning>,
    pub diagnostics: Vec<Diagnostic>,
    pub source_index: SourceIndex,
}

/// Truncates a string to at most `max_chars` Unicode scalar values for concise diagnostics.
pub fn truncate_text(s: &str, max_chars: usize) -> String {
    let mut out: String = s.chars().take(max_chars).collect();
    if s.chars().count() > max_chars {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box2d_overflow_and_intersection() {
        let container = Box2D::from_xywh(10.0, 20.0, 100.0, 40.0);
        let child = Box2D::from_xywh(10.0, 20.0, 112.0, 68.5);
        let (l, r, t, b) = child.overflow_against(&container);
        assert!((l - 0.0).abs() < 1e-9);
        assert!((r - 12.0).abs() < 1e-9);
        assert!((t - 0.0).abs() < 1e-9);
        assert!((b - 28.5).abs() < 1e-9);

        let (max_ov, dir) = child.max_overflow_against(&container);
        assert!((max_ov - 28.5).abs() < 1e-9);
        assert_eq!(dir, Direction::Bottom);

        let inter = container.intersect(&child).expect("must intersect");
        assert!((inter.width() - 100.0).abs() < 1e-9);
        assert!((inter.height() - 40.0).abs() < 1e-9);

        let inset = container.inset(10.0);
        assert!((inset.width() - 80.0).abs() < 1e-9);
        assert!((inset.height() - 20.0).abs() < 1e-9);
    }

    #[test]
    fn wcag_reference_contrast_values() {
        // Black on white = 21:1
        let bw = wcag_contrast(Rgba::BLACK, Rgba::WHITE);
        assert!((bw - 21.0).abs() < 1e-6);

        // #767676 on #ffffff is the canonical WCAG AA threshold (~4.54:1)
        let gray76 = Rgba::new(
            0x76 as f64 / 255.0,
            0x76 as f64 / 255.0,
            0x76 as f64 / 255.0,
            1.0,
        );
        let r = wcag_contrast(gray76, Rgba::WHITE);
        assert!((r - 4.54).abs() < 0.02, "expected ~4.54, got {r}");

        // #B8C2CC on #ffffff (~1.81:1)
        let pale = Rgba::new(
            0xB8 as f64 / 255.0,
            0xC2 as f64 / 255.0,
            0xCC as f64 / 255.0,
            1.0,
        );
        let rp = wcag_contrast(pale, Rgba::WHITE);
        assert!((rp - 1.81).abs() < 0.03, "expected ~1.81, got {rp}");

        // 25% alpha black over white => 0.75 gray (~1.83:1)
        let alpha_black = Rgba::new(0.0, 0.0, 0.0, 0.25);
        let ra = wcag_contrast(alpha_black, Rgba::WHITE);
        assert!(ra > 1.75 && ra < 1.95, "expected ~1.83, got {ra}");
    }

    #[test]
    fn alpha_compositing_source_over() {
        // 50% red over opaque white => (1.0, 0.5, 0.5, 1.0)
        let fg = Rgba::new(1.0, 0.0, 0.0, 0.5);
        let out = fg.composite_over(Rgba::WHITE);
        assert!((out.r - 1.0).abs() < 1e-6);
        assert!((out.g - 0.5).abs() < 1e-6);
        assert!((out.b - 0.5).abs() < 1e-6);
        assert!((out.a - 1.0).abs() < 1e-6);
    }

    #[test]
    fn rule_id_roundtrip() {
        for rule in RuleId::ALL {
            let parsed: RuleId = rule.as_str().parse().expect("valid rule");
            assert_eq!(parsed, rule);
        }
        assert!("unknown/rule".parse::<RuleId>().is_err());
    }
}
