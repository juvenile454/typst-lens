use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::Deserialize;

use crate::cli::CheckArgs;
use crate::model::{RuleId, Severity};

pub const CONFIG_FILE_NAME: &str = "typst-lens.toml";

/// Starter `typst-lens.toml` emitted by `typst-lens init`.
pub const STARTER_CONFIG: &str = r#"# typst-lens.toml — layout preflight configuration
# Documentation: https://github.com/juvenile454/typst-lens

[project]
# Optional defaults (CLI flags always take precedence)
ignore_system_fonts = false
ignore_embedded_fonts = false
offline = false
font_paths = []
# Font families whose "unknown font family" warnings are expected (case-insensitive)
allow_missing_fonts = []

[rules]
# Set any rule to "error", "warn", or "off" — or configure a rule table below.
"glyph/missing" = "error"

[rules."layout/clipped-overflow"]
severity = "error"
tolerance_pt = 1.5

[rules."layout/box-overflow"]
severity = "error"
tolerance_pt = 1.5
math_tolerance_pt = 3.0

[rules."layout/page-overflow"]
severity = "error"
tolerance_pt = 1.0
# margin = "10mm"        # optional inner safety margin from physical page edge

[rules."layout/text-overlap"]
severity = "error"
min_overlap_pt = 2.0
min_vertical_ratio = 0.25

[rules."a11y/contrast"]
severity = "warn"
min_ratio = 4.5          # WCAG 2.1 AA normal text
min_large_ratio = 3.0    # WCAG 2.1 AA large text (>= 18pt or >= 14pt bold)
check_raw = true         # deduplicated per code block and color pair

[ignore]
pages = []               # e.g. [1] to skip a decorative cover page
files = []               # glob patterns relative to config dir or Typst root, e.g. ["generated/*.typ"]
"#;

#[derive(Debug, Clone)]
pub struct ClippedOverflowConfig {
    pub tolerance_pt: f64,
}

impl Default for ClippedOverflowConfig {
    fn default() -> Self {
        Self { tolerance_pt: 1.5 }
    }
}

#[derive(Debug, Clone)]
pub struct BoxOverflowConfig {
    pub tolerance_pt: f64,
    pub math_tolerance_pt: f64,
}

impl Default for BoxOverflowConfig {
    fn default() -> Self {
        Self {
            tolerance_pt: 1.5,
            math_tolerance_pt: 3.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PageOverflowConfig {
    pub tolerance_pt: f64,
    pub margin_pt: Option<f64>,
}

impl Default for PageOverflowConfig {
    fn default() -> Self {
        Self {
            tolerance_pt: 1.0,
            margin_pt: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TextOverlapConfig {
    pub min_overlap_pt: f64,
    pub min_vertical_ratio: f64,
}

impl Default for TextOverlapConfig {
    fn default() -> Self {
        Self {
            min_overlap_pt: 2.0,
            min_vertical_ratio: 0.25,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ContrastConfig {
    pub min_ratio: f64,
    pub min_large_ratio: f64,
    pub check_raw: bool,
}

impl Default for ContrastConfig {
    fn default() -> Self {
        Self {
            min_ratio: 4.5,
            min_large_ratio: 3.0,
            check_raw: true,
        }
    }
}

/// Optional page inclusion filter parsed from `--pages` (1-based).
#[derive(Debug, Clone, Default)]
pub struct PageFilter {
    ranges: Vec<(usize, usize)>,
}

impl PageFilter {
    pub fn matches(&self, page_number: usize) -> bool {
        if self.ranges.is_empty() {
            return true;
        }
        self.ranges
            .iter()
            .any(|&(start, end)| page_number >= start && page_number <= end)
    }

    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }
}

/// Effective merged configuration (Defaults < `typst-lens.toml` < CLI flags).
#[derive(Debug, Clone)]
pub struct EffectiveConfig {
    pub config_path: Option<PathBuf>,
    /// Canonicalized directory containing the loaded `typst-lens.toml`, if any.
    pub config_dir: Option<PathBuf>,
    pub ignore_system_fonts: bool,
    pub ignore_embedded_fonts: bool,
    pub offline: bool,
    pub font_paths: Vec<PathBuf>,
    /// Font families whose `unknown font family` warnings are expected (case-insensitive).
    pub allow_missing_fonts: Vec<String>,
    pub strict: bool,
    pub severities: BTreeMap<RuleId, Severity>,
    pub clipped_overflow: ClippedOverflowConfig,
    pub box_overflow: BoxOverflowConfig,
    pub page_overflow: PageOverflowConfig,
    pub text_overlap: TextOverlapConfig,
    pub contrast: ContrastConfig,
    pub page_filter: PageFilter,
    pub ignore_pages: BTreeSet<usize>,
    pub ignore_files: GlobSet,
}

impl Default for EffectiveConfig {
    fn default() -> Self {
        let mut severities = BTreeMap::new();
        for rule in RuleId::ALL {
            severities.insert(rule, rule.default_severity());
        }
        Self {
            config_path: None,
            config_dir: None,
            ignore_system_fonts: false,
            ignore_embedded_fonts: false,
            offline: false,
            font_paths: Vec::new(),
            allow_missing_fonts: Vec::new(),
            strict: false,
            severities,
            clipped_overflow: ClippedOverflowConfig::default(),
            box_overflow: BoxOverflowConfig::default(),
            page_overflow: PageOverflowConfig::default(),
            text_overlap: TextOverlapConfig::default(),
            contrast: ContrastConfig::default(),
            page_filter: PageFilter::default(),
            ignore_pages: BTreeSet::new(),
            ignore_files: GlobSet::empty(),
        }
    }
}

impl EffectiveConfig {
    pub fn severity(&self, rule: RuleId) -> Severity {
        self.severities
            .get(&rule)
            .copied()
            .unwrap_or_else(|| rule.default_severity())
    }

    pub fn should_check_page(&self, page_number: usize) -> bool {
        self.page_filter.matches(page_number) && !self.ignore_pages.contains(&page_number)
    }

    pub fn is_file_ignored(&self, relative_file: &str) -> bool {
        !self.ignore_files.is_empty() && self.ignore_files.is_match(relative_file)
    }

    /// Checks `[ignore].files` against a path relative to the Typst project root and, when
    /// available, the same file's path relative to the directory of `typst-lens.toml`.
    pub fn is_file_ignored_rel(&self, typst_rel: &str, config_rel: Option<&str>) -> bool {
        self.is_file_ignored(typst_rel) || config_rel.is_some_and(|p| self.is_file_ignored(p))
    }

    /// Whether an `unknown font family` warning for `family` is explicitly allowed
    /// (case-insensitive, whitespace-trimmed match against `allow_missing_fonts`).
    pub fn is_font_warning_allowed(&self, family: &str) -> bool {
        let needle = family.trim().to_lowercase();
        if needle.is_empty() {
            return false;
        }
        self.allow_missing_fonts
            .iter()
            .any(|allowed| allowed.trim().to_lowercase() == needle)
    }

    /// Loads `typst-lens.toml` (explicit or auto-discovered) and merges CLI arguments on top.
    pub fn load_and_merge(input: &Path, args: &CheckArgs) -> Result<Self, String> {
        let mut cfg = if args.no_config {
            Self::default()
        } else if let Some(explicit) = &args.config {
            Self::from_toml_file(explicit)?
        } else if let Some(found) = discover_config_file(input, args.root.as_deref()) {
            Self::from_toml_file(&found)?
        } else {
            Self::default()
        };

        cfg.apply_cli_overrides(args)?;
        cfg.merge_allowed_missing_fonts(&args.allow_missing_fonts)?;
        Ok(cfg)
    }

    /// Appends `--allow-missing-font` families (trimmed; empty entries are rejected, matching
    /// the `project.allow_missing_fonts` TOML validation).
    fn merge_allowed_missing_fonts(&mut self, families: &[String]) -> Result<(), String> {
        for family in families {
            let trimmed = family.trim();
            if trimmed.is_empty() {
                return Err("`--allow-missing-font` values must not be empty".into());
            }
            self.allow_missing_fonts.push(trimmed.to_string());
        }
        Ok(())
    }

    pub fn from_toml_file(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("failed to read config file `{}`: {e}", path.display()))?;
        let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
        let mut cfg = Self::from_toml_str(&content, base_dir)
            .map_err(|e| format!("invalid config file `{}`: {e}", path.display()))?;
        cfg.config_path = Some(path.to_path_buf());
        cfg.config_dir =
            Some(fs::canonicalize(base_dir).unwrap_or_else(|_| base_dir.to_path_buf()));
        Ok(cfg)
    }

    pub fn from_toml_str(content: &str, base_dir: &Path) -> Result<Self, String> {
        let raw: RawConfig = toml::from_str(content).map_err(|e| e.to_string())?;
        let mut cfg = Self::default();

        if let Some(proj) = raw.project {
            if let Some(v) = proj.ignore_system_fonts {
                cfg.ignore_system_fonts = v;
            }
            if let Some(v) = proj.ignore_embedded_fonts {
                cfg.ignore_embedded_fonts = v;
            }
            if let Some(v) = proj.offline {
                cfg.offline = v;
            }
            for p in proj.font_paths {
                let resolved = if p.is_absolute() { p } else { base_dir.join(p) };
                cfg.font_paths.push(resolved);
            }
            for family in proj.allow_missing_fonts {
                let trimmed = family.trim();
                if trimmed.is_empty() {
                    return Err("`project.allow_missing_fonts` entries must not be empty".into());
                }
                cfg.allow_missing_fonts.push(trimmed.to_string());
            }
        }

        for (rule_name, val) in raw.rules {
            let rule: RuleId = rule_name.parse()?;
            match val {
                toml::Value::String(s) => {
                    let sev: Severity = s.parse()?;
                    cfg.severities.insert(rule, sev);
                }
                toml::Value::Table(table) => {
                    apply_rule_table(&mut cfg, rule, table)?;
                }
                other => {
                    return Err(format!(
                        "invalid value for rule `{rule_name}`: expected severity string or table, got {}",
                        other.type_str()
                    ));
                }
            }
        }

        if let Some(ign) = raw.ignore {
            for p in ign.pages {
                if p == 0 {
                    return Err("`ignore.pages` entries must be 1-based (>= 1)".into());
                }
                cfg.ignore_pages.insert(p);
            }
            if !ign.files.is_empty() {
                let mut builder = GlobSetBuilder::new();
                for pat in &ign.files {
                    let glob = Glob::new(pat).map_err(|e| {
                        format!("invalid glob pattern `{pat}` in `ignore.files`: {e}")
                    })?;
                    builder.add(glob);
                }
                cfg.ignore_files = builder
                    .build()
                    .map_err(|e| format!("failed to compile `ignore.files` globs: {e}"))?;
            }
        }

        Ok(cfg)
    }

    pub fn apply_cli_overrides(&mut self, args: &CheckArgs) -> Result<(), String> {
        if args.ignore_system_fonts {
            self.ignore_system_fonts = true;
        }
        if args.ignore_embedded_fonts {
            self.ignore_embedded_fonts = true;
        }
        if args.offline {
            self.offline = true;
        }
        if !args.font_paths.is_empty() {
            // CLI font paths prepend config paths so CLI fonts take priority.
            let mut merged = args.font_paths.clone();
            merged.extend(self.font_paths.iter().cloned());
            self.font_paths = merged;
        }
        if args.strict {
            self.strict = true;
        }
        if let Some(margin_str) = &args.margin {
            self.page_overflow.margin_pt = Some(parse_length_pt(margin_str)?);
        }
        if let Some(pages_str) = &args.pages {
            self.page_filter = parse_page_spec(pages_str)?;
        }
        for name in &args.allow {
            let rule: RuleId = name.parse()?;
            self.severities.insert(rule, Severity::Off);
        }
        for name in &args.warn {
            let rule: RuleId = name.parse()?;
            self.severities.insert(rule, Severity::Warn);
        }
        for name in &args.deny {
            let rule: RuleId = name.parse()?;
            self.severities.insert(rule, Severity::Error);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    #[serde(default)]
    project: Option<RawProjectConfig>,
    #[serde(default)]
    rules: BTreeMap<String, toml::Value>,
    #[serde(default)]
    ignore: Option<RawIgnoreConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProjectConfig {
    ignore_system_fonts: Option<bool>,
    ignore_embedded_fonts: Option<bool>,
    offline: Option<bool>,
    #[serde(default)]
    font_paths: Vec<PathBuf>,
    #[serde(default)]
    allow_missing_fonts: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawIgnoreConfig {
    #[serde(default)]
    pages: Vec<usize>,
    #[serde(default)]
    files: Vec<String>,
}

fn apply_rule_table(
    cfg: &mut EffectiveConfig,
    rule: RuleId,
    table: toml::map::Map<String, toml::Value>,
) -> Result<(), String> {
    let mut table = table;
    if let Some(sev_val) = table.remove("severity") {
        let s = sev_val.as_str().ok_or_else(|| {
            format!("`rules.\"{rule}\".severity` must be a string (`error`, `warn`, or `off`)")
        })?;
        cfg.severities.insert(rule, s.parse()?);
    }

    match rule {
        RuleId::GlyphMissing => {}
        RuleId::LayoutClippedOverflow => {
            if let Some(v) = table.remove("tolerance_pt") {
                cfg.clipped_overflow.tolerance_pt =
                    expect_non_neg_f64(&v, "layout/clipped-overflow", "tolerance_pt")?;
            }
        }
        RuleId::LayoutBoxOverflow => {
            if let Some(v) = table.remove("tolerance_pt") {
                cfg.box_overflow.tolerance_pt =
                    expect_non_neg_f64(&v, "layout/box-overflow", "tolerance_pt")?;
            }
            if let Some(v) = table.remove("math_tolerance_pt") {
                cfg.box_overflow.math_tolerance_pt =
                    expect_non_neg_f64(&v, "layout/box-overflow", "math_tolerance_pt")?;
            }
        }
        RuleId::LayoutPageOverflow => {
            if let Some(v) = table.remove("tolerance_pt") {
                cfg.page_overflow.tolerance_pt =
                    expect_non_neg_f64(&v, "layout/page-overflow", "tolerance_pt")?;
            }
            if let Some(v) = table.remove("margin") {
                let s = v.as_str().ok_or_else(|| {
                    "`rules.\"layout/page-overflow\".margin` must be a length string (e.g. `\"10mm\"`)"
                        .to_string()
                })?;
                cfg.page_overflow.margin_pt = Some(parse_length_pt(s)?);
            }
        }
        RuleId::LayoutTextOverlap => {
            if let Some(v) = table.remove("min_overlap_pt") {
                cfg.text_overlap.min_overlap_pt =
                    expect_non_neg_f64(&v, "layout/text-overlap", "min_overlap_pt")?;
            }
            if let Some(v) = table.remove("min_vertical_ratio") {
                let ratio = expect_non_neg_f64(&v, "layout/text-overlap", "min_vertical_ratio")?;
                if ratio > 1.0 {
                    return Err(
                        "`rules.\"layout/text-overlap\".min_vertical_ratio` must be in 0.0..=1.0"
                            .into(),
                    );
                }
                cfg.text_overlap.min_vertical_ratio = ratio;
            }
        }
        RuleId::A11yContrast => {
            if let Some(v) = table.remove("min_ratio") {
                cfg.contrast.min_ratio = expect_non_neg_f64(&v, "a11y/contrast", "min_ratio")?;
            }
            if let Some(v) = table.remove("min_large_ratio") {
                cfg.contrast.min_large_ratio =
                    expect_non_neg_f64(&v, "a11y/contrast", "min_large_ratio")?;
            }
            if let Some(v) = table.remove("check_raw") {
                cfg.contrast.check_raw = v.as_bool().ok_or_else(|| {
                    "`rules.\"a11y/contrast\".check_raw` must be a boolean".to_string()
                })?;
            }
        }
    }

    if let Some((unknown_key, _)) = table.into_iter().next() {
        return Err(format!(
            "unknown option `{unknown_key}` in `[rules.\"{rule}\"]`"
        ));
    }
    Ok(())
}

fn expect_non_neg_f64(val: &toml::Value, rule: &str, key: &str) -> Result<f64, String> {
    let num = match val {
        toml::Value::Float(f) => *f,
        toml::Value::Integer(i) => *i as f64,
        _ => {
            return Err(format!(
                "`rules.\"{rule}\".{key}` must be a number, got {}",
                val.type_str()
            ));
        }
    };
    if !num.is_finite() || num < 0.0 {
        return Err(format!(
            "`rules.\"{rule}\".{key}` must be a finite non-negative number"
        ));
    }
    Ok(num)
}

/// Discovers `typst-lens.toml` by walking upward from `input`'s directory up to `--root` or `.git`.
pub fn discover_config_file(input: &Path, explicit_root: Option<&Path>) -> Option<PathBuf> {
    let canonical_input = input.canonicalize().ok()?;
    let start_dir = if canonical_input.is_dir() {
        canonical_input
    } else {
        canonical_input.parent()?.to_path_buf()
    };
    let stop_root = explicit_root.and_then(|r| r.canonicalize().ok());

    let mut cur: &Path = &start_dir;
    loop {
        let candidate = cur.join(CONFIG_FILE_NAME);
        if candidate.is_file() {
            return Some(candidate);
        }
        if let Some(root) = &stop_root {
            if cur == root {
                return None;
            }
        } else if cur.join(".git").exists() {
            return None;
        }
        cur = cur.parent()?;
    }
}

/// Parses a physical length string (`pt`, `mm`, `cm`, `in`, or `0`) into Typst points (`pt`).
pub fn parse_length_pt(input: &str) -> Result<f64, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("empty length value".into());
    }
    if s == "0" || s == "0.0" {
        return Ok(0.0);
    }

    let (num_str, factor) = if let Some(n) = s.strip_suffix("pt") {
        (n, 1.0)
    } else if let Some(n) = s.strip_suffix("mm") {
        (n, 72.0 / 25.4)
    } else if let Some(n) = s.strip_suffix("cm") {
        (n, 72.0 / 2.54)
    } else if let Some(n) = s.strip_suffix("in") {
        (n, 72.0)
    } else {
        return Err(format!(
            "invalid length `{input}`: expected unit `pt`, `mm`, `cm`, or `in` (e.g. `10mm`, `20pt`)"
        ));
    };

    let val: f64 = num_str
        .trim()
        .parse()
        .map_err(|_| format!("invalid numeric value in length `{input}`"))?;
    if !val.is_finite() || val < 0.0 {
        return Err(format!(
            "invalid length `{input}`: must be a finite non-negative value"
        ));
    }
    Ok(val * factor)
}

/// Parses a 1-based page specification like `"1-3,5"` or `"2"`.
pub fn parse_page_spec(input: &str) -> Result<PageFilter, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("empty --pages specification".into());
    }
    let mut ranges = Vec::new();
    for part in s.split(',') {
        let p = part.trim();
        if p.is_empty() {
            return Err(format!(
                "invalid --pages specification `{input}`: empty segment"
            ));
        }
        if let Some((a, b)) = p.split_once('-') {
            let start: usize = a
                .trim()
                .parse()
                .map_err(|_| format!("invalid page number `{a}` in `{input}`"))?;
            let end: usize = b
                .trim()
                .parse()
                .map_err(|_| format!("invalid page number `{b}` in `{input}`"))?;
            if start == 0 || end == 0 {
                return Err(format!("page numbers in `{input}` must be 1-based (>= 1)"));
            }
            if start > end {
                return Err(format!(
                    "invalid page range `{p}` in `{input}`: start > end"
                ));
            }
            ranges.push((start, end));
        } else {
            let page: usize = p
                .parse()
                .map_err(|_| format!("invalid page number `{p}` in `{input}`"))?;
            if page == 0 {
                return Err(format!("page numbers in `{input}` must be 1-based (>= 1)"));
            }
            ranges.push((page, page));
        }
    }
    Ok(PageFilter { ranges })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_parser_units() {
        assert!((parse_length_pt("20pt").unwrap() - 20.0).abs() < 1e-9);
        assert!((parse_length_pt("10mm").unwrap() - (10.0 * 72.0 / 25.4)).abs() < 1e-6);
        assert!((parse_length_pt("1cm").unwrap() - (72.0 / 2.54)).abs() < 1e-6);
        assert!((parse_length_pt("0.5in").unwrap() - 36.0).abs() < 1e-9);
        assert!((parse_length_pt("0").unwrap() - 0.0).abs() < 1e-9);
        assert!(parse_length_pt("-5pt").is_err());
        assert!(parse_length_pt("15px").is_err());
        assert!(parse_length_pt("abc").is_err());
    }

    #[test]
    fn page_spec_parser() {
        let pf = parse_page_spec("1-3, 5").unwrap();
        assert!(pf.matches(1));
        assert!(pf.matches(2));
        assert!(pf.matches(3));
        assert!(!pf.matches(4));
        assert!(pf.matches(5));
        assert!(!pf.matches(6));

        assert!(parse_page_spec("0").is_err());
        assert!(parse_page_spec("5-2").is_err());
        assert!(parse_page_spec("1,").is_err());
        assert!(parse_page_spec("abc").is_err());
    }

    #[test]
    fn starter_config_parses_cleanly() {
        let cfg = EffectiveConfig::from_toml_str(STARTER_CONFIG, Path::new(".")).unwrap();
        assert_eq!(cfg.severity(RuleId::GlyphMissing), Severity::Error);
        assert_eq!(cfg.severity(RuleId::A11yContrast), Severity::Warn);
        assert!((cfg.box_overflow.tolerance_pt - 1.5).abs() < 1e-9);
        assert!((cfg.box_overflow.math_tolerance_pt - 3.0).abs() < 1e-9);
        assert!((cfg.contrast.min_ratio - 4.5).abs() < 1e-9);
        assert!(cfg.contrast.check_raw);
        assert!(cfg.allow_missing_fonts.is_empty());
    }

    #[test]
    fn removed_apca_options_are_rejected() {
        for key in [
            "standard = \"apca\"",
            "apca_min_lc = 60.0",
            "apca_min_large_lc = 45.0",
        ] {
            let toml = format!("[rules.\"a11y/contrast\"]\n{key}\n");
            assert!(
                EffectiveConfig::from_toml_str(&toml, Path::new(".")).is_err(),
                "`{key}` must be rejected"
            );
        }
    }

    #[test]
    fn allow_missing_fonts_parsed_and_matched_case_insensitively() {
        let toml = r#"
[project]
allow_missing_fonts = ["Libertinus Serif", "  BrandSans  "]
"#;
        let cfg = EffectiveConfig::from_toml_str(toml, Path::new(".")).unwrap();
        assert_eq!(
            cfg.allow_missing_fonts,
            vec!["Libertinus Serif", "BrandSans"]
        );
        assert!(cfg.is_font_warning_allowed("libertinus serif"));
        assert!(cfg.is_font_warning_allowed("  LIBERTINUS SERIF "));
        assert!(cfg.is_font_warning_allowed("brandsans"));
        assert!(!cfg.is_font_warning_allowed("Brand Sans"));
        assert!(!cfg.is_font_warning_allowed(""));
        assert!(!EffectiveConfig::default().is_font_warning_allowed("Libertinus Serif"));

        let empty_entry = r#"
[project]
allow_missing_fonts = ["  "]
"#;
        assert!(EffectiveConfig::from_toml_str(empty_entry, Path::new(".")).is_err());
    }

    #[test]
    fn cli_allowed_missing_fonts_are_trimmed_and_validated() {
        let mut cfg = EffectiveConfig::from_toml_str(
            "[project]\nallow_missing_fonts = [\"BrandSans\"]\n",
            Path::new("."),
        )
        .unwrap();
        cfg.merge_allowed_missing_fonts(&["  Libertinus Serif ".to_string()])
            .unwrap();
        assert_eq!(
            cfg.allow_missing_fonts,
            vec!["BrandSans", "Libertinus Serif"]
        );
        assert!(cfg.is_font_warning_allowed("libertinus serif"));
        assert!(cfg.merge_allowed_missing_fonts(&[" ".to_string()]).is_err());
        assert!(cfg.merge_allowed_missing_fonts(&[String::new()]).is_err());
    }

    #[test]
    fn config_dir_is_canonical_parent_of_loaded_file() {
        let dir =
            std::env::temp_dir().join(format!("typst-lens-config-dir-test-{}", std::process::id()));
        let nested = dir.join("sub");
        fs::create_dir_all(&nested).unwrap();
        let cfg_path = nested.join(CONFIG_FILE_NAME);
        fs::write(&cfg_path, "[project]\noffline = true\n").unwrap();

        // Load through a non-canonical path containing `..`.
        let indirect = nested.join("..").join("sub").join(CONFIG_FILE_NAME);
        let cfg = EffectiveConfig::from_toml_file(&indirect).unwrap();
        let expected = fs::canonicalize(&nested).unwrap();
        assert_eq!(cfg.config_dir.as_deref(), Some(expected.as_path()));
        assert_eq!(cfg.config_path.as_deref(), Some(indirect.as_path()));
        assert!(cfg.offline);

        assert!(EffectiveConfig::default().config_dir.is_none());
        let from_str = EffectiveConfig::from_toml_str("", Path::new(".")).unwrap();
        assert!(from_str.config_dir.is_none());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn file_ignored_rel_checks_both_relative_paths() {
        let toml = r#"
[ignore]
files = ["generated/*.typ"]
"#;
        let cfg = EffectiveConfig::from_toml_str(toml, Path::new(".")).unwrap();
        assert!(cfg.is_file_ignored_rel("generated/a.typ", None));
        assert!(cfg.is_file_ignored_rel("docs/generated/a.typ", Some("generated/a.typ")));
        assert!(cfg.is_file_ignored_rel("generated/a.typ", Some("other/a.typ")));
        assert!(!cfg.is_file_ignored_rel("docs/generated/a.typ", None));
        assert!(!cfg.is_file_ignored_rel("main.typ", Some("docs/main.typ")));
        assert!(
            !EffectiveConfig::default()
                .is_file_ignored_rel("generated/a.typ", Some("generated/a.typ"))
        );
    }

    #[test]
    fn rejects_unknown_rule_or_option() {
        let bad_rule = r#"
[rules]
"layout/does-not-exist" = "error"
"#;
        assert!(EffectiveConfig::from_toml_str(bad_rule, Path::new(".")).is_err());

        let bad_opt = r#"
[rules."layout/box-overflow"]
bogus_key = 42
"#;
        assert!(EffectiveConfig::from_toml_str(bad_opt, Path::new(".")).is_err());
    }
}
