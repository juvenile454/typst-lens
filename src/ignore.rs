use std::collections::{HashMap, HashSet};

use typst::syntax::{LinkedNode, Source, SyntaxKind};

use crate::model::{Diagnostic, RuleId, SourceLocation, SpanOrigin};

/// Warning produced when an inline ignore directive contains an unknown rule ID or syntax issue.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IgnoreWarning {
    pub file: String,
    pub line: usize,
    pub message: String,
}

/// Per-file suppression table extracted strictly from Typst AST comment nodes.
#[derive(Debug, Default, Clone)]
pub struct FileSuppressions {
    pub file_rules: HashSet<RuleId>,
    /// 1-based target line -> suppressed rules.
    pub line_rules: HashMap<usize, HashSet<RuleId>>,
}

/// Document-wide suppression index keyed by `SourceLocation::file_id_key`.
#[derive(Debug, Default, Clone)]
pub struct SuppressionSet {
    pub files: HashMap<u64, FileSuppressions>,
    pub warnings: Vec<IgnoreWarning>,
}

impl SuppressionSet {
    /// Extracts inline and file-level ignore directives from one parsed Typst [`Source`].
    pub fn add_source(&mut self, file_id_key: u64, file_name: &str, source: &Source) {
        let (file_sup, mut warns) = parse_source_suppressions(file_name, source);
        self.warnings.append(&mut warns);
        if !file_sup.file_rules.is_empty() || !file_sup.line_rules.is_empty() {
            self.files.insert(file_id_key, file_sup);
        }
    }

    /// Returns `true` if `diag` is suppressed by a file-level or line-level ignore directive.
    ///
    /// - The primary `location` is checked against both `ignore-file[...]` and `ignore[...]`.
    /// - Every entry of `related_locations` is checked against line-level `ignore[...]`
    ///   directives, so either side of a pair finding can carry the ignore.
    /// - File-level `ignore-file[...]` of a related location only counts when that location
    ///   originates from the project itself, so a third-party package can never silence a
    ///   finding that lives in project code.
    pub fn is_suppressed(&self, diag: &Diagnostic) -> bool {
        if let Some(loc) = &diag.location
            && (self.file_level(loc, &diag.rule) || self.line_level(loc, &diag.rule))
        {
            return true;
        }
        diag.related_locations.iter().any(|rel| {
            self.line_level(rel, &diag.rule)
                || (rel.origin == SpanOrigin::Project && self.file_level(rel, &diag.rule))
        })
    }

    fn file_level(&self, loc: &SourceLocation, rule: &RuleId) -> bool {
        self.files
            .get(&loc.file_id_key)
            .is_some_and(|f| f.file_rules.contains(rule))
    }

    fn line_level(&self, loc: &SourceLocation, rule: &RuleId) -> bool {
        self.files
            .get(&loc.file_id_key)
            .and_then(|f| f.line_rules.get(&loc.line))
            .is_some_and(|rules| rules.contains(rule))
    }
}

/// Parses suppression directives strictly from `SyntaxKind::LineComment` and
/// `SyntaxKind::BlockComment` nodes in `source`'s AST.
pub fn parse_source_suppressions(
    file_name: &str,
    source: &Source,
) -> (FileSuppressions, Vec<IgnoreWarning>) {
    let mut sup = FileSuppressions::default();
    let mut warnings = Vec::new();
    let lines = source.lines();
    let text = source.text();

    let mut comments: Vec<(usize, usize, String)> = Vec::new();
    let root = LinkedNode::new(source.root());
    collect_comment_nodes(&root, &mut comments);

    // Shadow mask over `text`: `true` for every byte that belongs to a comment node.
    let mut in_comment = vec![false; text.len()];
    for (s, e, _) in &comments {
        for flag in &mut in_comment[*s..(*e).min(text.len())] {
            *flag = true;
        }
    }

    // Precompute which 1-based lines contain non-comment, non-whitespace code.
    let total_lines = lines.len_lines();
    let mut line_has_code = vec![false; total_lines + 1];
    for line_idx in 0..total_lines {
        if let Some(range) = lines.line_to_range(line_idx) {
            line_has_code[line_idx + 1] = has_non_comment_code(text, range, &in_comment);
        }
    }

    for (start_byte, end_byte, raw_comment) in comments {
        let Some(start_line_idx) = lines.byte_to_line(start_byte) else {
            continue;
        };
        let end_line_idx = lines
            .byte_to_line(end_byte.saturating_sub(1).max(start_byte))
            .unwrap_or(start_line_idx);
        let start_line = start_line_idx + 1;
        let end_line = end_line_idx + 1;

        let inner = strip_comment_delimiters(&raw_comment);
        let Some(directive) = parse_directive(inner) else {
            continue;
        };

        // Comment-masked code detection around the directive: real code before the comment on
        // its first line and/or after the comment on its last line.
        let code_before = lines
            .line_to_range(start_line_idx)
            .is_some_and(|r| has_non_comment_code(text, r.start..start_byte, &in_comment));
        let code_after = lines
            .line_to_range(end_line_idx)
            .is_some_and(|r| has_non_comment_code(text, end_byte..r.end, &in_comment));

        let mut parsed_rules = Vec::new();
        for token in directive.rule_tokens {
            match token.parse::<RuleId>() {
                Ok(rule) => parsed_rules.push(rule),
                Err(_) => {
                    warnings.push(IgnoreWarning {
                        file: file_name.to_string(),
                        line: start_line,
                        message: format!(
                            "unknown rule `{token}` in `typst-lens` ignore directive (use full IDs like `layout/box-overflow`)"
                        ),
                    });
                }
            }
        }

        if parsed_rules.is_empty() {
            continue;
        }

        match directive.kind {
            DirectiveKind::IgnoreFile => {
                if start_line <= 10 {
                    for r in parsed_rules {
                        sup.file_rules.insert(r);
                    }
                } else {
                    warnings.push(IgnoreWarning {
                        file: file_name.to_string(),
                        line: start_line,
                        message: "`typst-lens: ignore-file[...]` must appear within the first 10 lines of the file".into(),
                    });
                }
            }
            DirectiveKind::IgnoreLine => {
                let mut targets: Vec<usize> = Vec::new();
                if code_before {
                    targets.push(start_line);
                }
                if code_after && !targets.contains(&end_line) {
                    targets.push(end_line);
                }
                if targets.is_empty() {
                    // Standalone directive: applies to the next line with real code.
                    targets.extend(((end_line + 1)..=total_lines).find(|&ln| line_has_code[ln]));
                }
                for target in targets {
                    let entry = sup.line_rules.entry(target).or_default();
                    for r in &parsed_rules {
                        entry.insert(*r);
                    }
                }
            }
        }
    }

    (sup, warnings)
}

fn collect_comment_nodes(node: &LinkedNode<'_>, out: &mut Vec<(usize, usize, String)>) {
    match node.kind() {
        SyntaxKind::LineComment | SyntaxKind::BlockComment => {
            let range = node.range();
            out.push((range.start, range.end, node.get().leaf_text().to_string()));
        }
        _ => {
            for child in node.children() {
                collect_comment_nodes(&child, out);
            }
        }
    }
}

/// Returns `true` if `range` contains a non-whitespace character outside of any comment.
fn has_non_comment_code(text: &str, range: std::ops::Range<usize>, in_comment: &[bool]) -> bool {
    let start = range.start;
    text.get(range).is_some_and(|slice| {
        slice
            .char_indices()
            .any(|(rel, ch)| !ch.is_whitespace() && !in_comment[start + rel])
    })
}

fn strip_comment_delimiters(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("//") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("/*") {
        rest.strip_suffix("*/").unwrap_or(rest).trim()
    } else {
        trimmed
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum DirectiveKind {
    IgnoreLine,
    IgnoreFile,
}

struct ParsedDirective<'a> {
    kind: DirectiveKind,
    rule_tokens: Vec<&'a str>,
}

fn parse_directive(comment_body: &str) -> Option<ParsedDirective<'_>> {
    // Allow optional leading `typst-lens:` after comment marker.
    let rest = comment_body.strip_prefix("typst-lens:")?.trim();
    let (kind, after_kw) = if let Some(r) = rest.strip_prefix("ignore-file") {
        (DirectiveKind::IgnoreFile, r.trim_start())
    } else if let Some(r) = rest.strip_prefix("ignore") {
        (DirectiveKind::IgnoreLine, r.trim_start())
    } else {
        return None;
    };

    let inside_brackets = after_kw.strip_prefix('[')?;
    let end_bracket = inside_brackets.find(']')?;
    let list = &inside_brackets[..end_bracket];
    let rule_tokens: Vec<&str> = list
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if rule_tokens.is_empty() {
        return None;
    }

    Some(ParsedDirective { kind, rule_tokens })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_line_trailing_and_file_ignores_and_ignores_strings() {
        let src_text = r#"// typst-lens: ignore-file[a11y/contrast]
#let fake = "// typst-lens: ignore[layout/box-overflow]"

// typst-lens: ignore[layout/text-overlap] -- intentional drop shadow
#place(dx: 1pt)[Title]

#text[Hello] // typst-lens: ignore[layout/page-overflow, glyph/missing]

// typst-lens: ignore[box-overflow]
#block[Typo test]
"#;
        let source = Source::detached(src_text);
        let (sup, warns) = parse_source_suppressions("test.typ", &source);

        assert!(sup.file_rules.contains(&RuleId::A11yContrast));
        // Line 2 is a string literal -> MUST NOT suppress line 2 or line 3!
        assert!(!sup.line_rules.contains_key(&2));
        assert!(!sup.line_rules.contains_key(&3));
        // Line 4 standalone comment suppresses line 5
        assert!(
            sup.line_rules
                .get(&5)
                .is_some_and(|s| s.contains(&RuleId::LayoutTextOverlap))
        );
        // Line 7 trailing comment suppresses line 7
        let l7 = sup.line_rules.get(&7).expect("line 7 suppressed");
        assert!(l7.contains(&RuleId::LayoutPageOverflow));
        assert!(l7.contains(&RuleId::GlyphMissing));
        // Line 9 unknown rule `box-overflow` emits warning
        assert_eq!(warns.len(), 1);
        assert_eq!(warns[0].line, 9);
        assert!(warns[0].message.contains("box-overflow"));
    }

    #[test]
    fn ignores_block_comments_and_rejects_late_ignore_file() {
        let mut lines = String::new();
        for i in 1..=12 {
            lines.push_str(&format!("Line {i}\n"));
        }
        lines.push_str("/* typst-lens: ignore-file[a11y/contrast] */\n");
        lines.push_str("/* typst-lens: ignore[layout/box-overflow] */\n");
        lines.push_str("#block[Next]\n");

        let source = Source::detached(lines);
        let (sup, warns) = parse_source_suppressions("late.typ", &source);
        assert!(!sup.file_rules.contains(&RuleId::A11yContrast));
        assert_eq!(warns.len(), 1);
        assert_eq!(warns[0].line, 13);
        assert!(
            sup.line_rules
                .get(&15)
                .is_some_and(|s| s.contains(&RuleId::LayoutBoxOverflow))
        );
    }

    fn lines_with(sup: &FileSuppressions, rule: RuleId) -> Vec<usize> {
        let mut v: Vec<usize> = sup
            .line_rules
            .iter()
            .filter(|(_, rules)| rules.contains(&rule))
            .map(|(line, _)| *line)
            .collect();
        v.sort_unstable();
        v
    }

    fn parse(text: &str) -> (FileSuppressions, Vec<IgnoreWarning>) {
        parse_source_suppressions("t.typ", &Source::detached(text))
    }

    #[test]
    fn prefix_block_comment_targets_its_own_line_only() {
        let (sup, warns) = parse(
            "/* typst-lens: ignore[a11y/contrast] */ #text(fill: rgb(\"#aaa\"))[Muted]\n\n#text(fill: rgb(\"#aaa\"))[Second]\n",
        );
        assert!(warns.is_empty());
        assert_eq!(lines_with(&sup, RuleId::A11yContrast), vec![1]);
    }

    #[test]
    fn two_comments_on_one_line_target_next_code_line() {
        for first in [
            "/* note */ // typst-lens: ignore[a11y/contrast]",
            "/* note */ /* typst-lens: ignore[a11y/contrast] */",
        ] {
            let text = format!("{first}\n#text(fill: rgb(\"#aaa\"))[Target]\n");
            let (sup, _) = parse(&text);
            assert_eq!(lines_with(&sup, RuleId::A11yContrast), vec![2], "{first}");
        }
    }

    #[test]
    fn standalone_directive_skips_comment_only_lines() {
        let (sup, _) = parse(
            "// typst-lens: ignore[a11y/contrast]\n/* other\n comment */\n// more\n\n#text[Target]\n",
        );
        assert_eq!(lines_with(&sup, RuleId::A11yContrast), vec![6]);
    }

    #[test]
    fn multiline_block_comment_with_trailing_code_targets_end_line() {
        let (sup, _) = parse(
            "/* typst-lens:\n ignore[a11y/contrast] */ #text(fill: rgb(\"#aaa\"))[Target]\n#text[Next]\n",
        );
        assert_eq!(lines_with(&sup, RuleId::A11yContrast), vec![2]);
    }

    #[test]
    fn multiline_block_comment_with_code_on_both_sides_targets_both_lines() {
        let (sup, _) =
            parse("#text[A] /* typst-lens:\n ignore[a11y/contrast] */ #text[B]\n#text[Next]\n");
        assert_eq!(lines_with(&sup, RuleId::A11yContrast), vec![1, 2]);
    }

    #[test]
    fn single_line_comment_between_code_targets_line_once() {
        let (sup, _) =
            parse("#text[A] /* typst-lens: ignore[a11y/contrast] */ #text[B]\n#text[C]\n");
        assert_eq!(lines_with(&sup, RuleId::A11yContrast), vec![1]);
    }

    #[test]
    fn multiline_standalone_block_comment_targets_next_code_line() {
        let (sup, _) = parse("/* typst-lens:\n ignore[a11y/contrast] */\n\n#text[Target]\n");
        assert_eq!(lines_with(&sup, RuleId::A11yContrast), vec![4]);
    }

    fn loc(key: u64, line: usize, origin: SpanOrigin) -> SourceLocation {
        SourceLocation {
            file: format!("f{key}.typ"),
            file_id_key: key,
            line,
            column: 1,
            byte_range: 0..1,
            origin,
        }
    }

    fn pair_diag(primary: SourceLocation, related: SourceLocation) -> Diagnostic {
        Diagnostic {
            rule: RuleId::LayoutTextOverlap,
            severity: crate::model::Severity::Warn,
            page: 1,
            message: "overlap".into(),
            location: Some(primary),
            related_locations: vec![related],
            notes: Vec::new(),
            hint: None,
            metrics: serde_json::Value::Null,
        }
    }

    fn set_for(key: u64, text: &str) -> SuppressionSet {
        let mut set = SuppressionSet::default();
        set.add_source(key, "t.typ", &Source::detached(text));
        set
    }

    #[test]
    fn pair_suppressed_by_ignore_on_either_side() {
        let diag = pair_diag(
            loc(1, 2, SpanOrigin::Project),
            loc(1, 4, SpanOrigin::Project),
        );
        // Ignore targeting primary line 2.
        let a = set_for(
            1,
            "#text[x]\n#text[A] // typst-lens: ignore[layout/text-overlap]\n\n#text[B]\n",
        );
        assert!(a.is_suppressed(&diag));
        // Ignore targeting related line 4.
        let b = set_for(
            1,
            "#text[x]\n#text[A]\n\n#text[B] // typst-lens: ignore[layout/text-overlap]\n",
        );
        assert!(b.is_suppressed(&diag));
        // Ignore on an unrelated line 1 does not suppress.
        let c = set_for(
            1,
            "#text[x] // typst-lens: ignore[layout/text-overlap]\n#text[A]\n\n#text[B]\n",
        );
        assert!(!c.is_suppressed(&diag));
        // Other rule on line 2 does not suppress.
        let d = set_for(
            1,
            "#text[x]\n#text[A] // typst-lens: ignore[a11y/contrast]\n\n#text[B]\n",
        );
        assert!(!d.is_suppressed(&diag));
    }

    #[test]
    fn related_file_level_ignore_only_counts_for_project_origin() {
        let ignore_file = "// typst-lens: ignore-file[layout/text-overlap]\n#text[x]\n";

        // Related location in a package: its `ignore-file` must NOT suppress.
        let mut set = SuppressionSet::default();
        set.add_source(2, "pkg.typ", &Source::detached(ignore_file));
        let diag = pair_diag(
            loc(1, 2, SpanOrigin::Project),
            loc(2, 2, SpanOrigin::Package),
        );
        assert!(!set.is_suppressed(&diag));

        // Related location in the project: its `ignore-file` DOES suppress.
        let diag = pair_diag(
            loc(1, 2, SpanOrigin::Project),
            loc(2, 2, SpanOrigin::Project),
        );
        assert!(set.is_suppressed(&diag));

        // Primary location file-level ignore always applies.
        let mut set = SuppressionSet::default();
        set.add_source(1, "main.typ", &Source::detached(ignore_file));
        let diag = pair_diag(
            loc(1, 2, SpanOrigin::Project),
            loc(2, 2, SpanOrigin::Package),
        );
        assert!(set.is_suppressed(&diag));
    }

    #[test]
    fn related_line_level_ignore_applies_for_package_origin() {
        let mut set = SuppressionSet::default();
        set.add_source(
            2,
            "pkg.typ",
            &Source::detached("#text[x]\n#text[A] // typst-lens: ignore[layout/text-overlap]\n"),
        );
        let diag = pair_diag(
            loc(1, 2, SpanOrigin::Project),
            loc(2, 2, SpanOrigin::Package),
        );
        assert!(set.is_suppressed(&diag));
    }
}
