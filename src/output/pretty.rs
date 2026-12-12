use std::ops::Range;

use codespan_reporting::diagnostic::{Diagnostic as CsDiag, Label};
use codespan_reporting::files::{Error as CsError, Files, line_starts};
use codespan_reporting::term::{
    self, Config, DisplayStyle,
    termcolor::{Color, ColorSpec, StandardStream, WriteColor},
};

use crate::cli::ColorChoice;
use crate::model::{
    CompilerWarning, CompilerWarningKind, Diagnostic, Report, Severity, SourceIndex,
};
use crate::resolve_term_color;

struct SourceIndexFiles<'a> {
    index: &'a SourceIndex,
}

impl<'a> Files<'a> for SourceIndexFiles<'a> {
    type FileId = u64;
    type Name = &'a str;
    type Source = &'a str;

    fn name(&'a self, id: u64) -> Result<Self::Name, CsError> {
        self.index
            .get(id)
            .map(|e| e.name.as_str())
            .ok_or(CsError::FileMissing)
    }

    fn source(&'a self, id: u64) -> Result<Self::Source, CsError> {
        self.index
            .get(id)
            .map(|e| e.content.as_str())
            .ok_or(CsError::FileMissing)
    }

    fn line_index(&'a self, id: u64, byte_index: usize) -> Result<usize, CsError> {
        let src = self.source(id)?;
        let starts: Vec<usize> = line_starts(src).collect();
        Ok(match starts.binary_search(&byte_index) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        })
    }

    fn line_range(&'a self, id: u64, line_index: usize) -> Result<Range<usize>, CsError> {
        let src = self.source(id)?;
        let starts: Vec<usize> = line_starts(src).collect();
        let start = *starts.get(line_index).ok_or(CsError::LineTooLarge {
            given: line_index,
            max: starts.len(),
        })?;
        let end = starts.get(line_index + 1).copied().unwrap_or(src.len());
        Ok(start..end)
    }
}

/// Emits reports to `stdout` in `pretty` (rich) or `short` (single-line) mode.
pub fn emit_stdout(reports: &[Report], short: bool, color: ColorChoice) -> Result<(), String> {
    let is_tty = std::io::IsTerminal::is_terminal(&std::io::stdout());
    let mut stdout = StandardStream::stdout(resolve_term_color(color, is_tty));
    write_reports(reports, short, &mut stdout)
}

/// Writes reports in `pretty` or `short` format to any [`WriteColor`] destination.
///
/// Per report: compiler warnings, then linter diagnostics, then report notes, then (in
/// `pretty` mode only) the summary line.
pub fn write_reports(
    reports: &[Report],
    short: bool,
    dest: &mut dyn WriteColor,
) -> Result<(), String> {
    let mut cfg = Config {
        tab_width: 2,
        ..Default::default()
    };
    if short {
        cfg.display_style = DisplayStyle::Short;
    }

    for report in reports {
        let files = SourceIndexFiles {
            index: &report.source_index,
        };

        for cw in &report.compiler_warnings {
            if short {
                write_short_compiler_warning(dest, report, cw)?;
            } else {
                let cs = compiler_warning_to_codespan(cw, report);
                term::emit(dest, &cfg, &files, &cs)
                    .map_err(|e| format!("failed to render compiler warning: {e}"))?;
            }
        }

        for diag in &report.diagnostics {
            let cs = to_codespan_diagnostic(diag, &report.source_index);
            term::emit(dest, &cfg, &files, &cs)
                .map_err(|e| format!("failed to render diagnostic: {e}"))?;
        }

        for note in &report.notes {
            write_report_note(dest, report, note, short)?;
        }

        if !short {
            write_summary_line(dest, report)?;
        }
    }

    Ok(())
}

/// Diagnostic code shown for a Typst compiler warning.
fn compiler_warning_code(cw: &CompilerWarning) -> &'static str {
    match cw.kind {
        CompilerWarningKind::UnknownFontFamily => "typst/font",
        CompilerWarningKind::Other => "typst/compiler",
    }
}

fn compiler_warning_to_codespan(cw: &CompilerWarning, report: &Report) -> CsDiag<u64> {
    let mut labels = Vec::new();
    let mut notes = Vec::new();

    match &cw.location {
        Some(loc) => match locate_in_index(&report.source_index, &loc.file, loc.line, loc.column) {
            Some((key, range)) => labels.push(Label::primary(key, range)),
            None => notes.push(format!(
                "location: {}:{}:{}",
                loc.file, loc.line, loc.column
            )),
        },
        None => notes.push(format!("location: {} (no source span)", report.input)),
    }
    for hint in &cw.hints {
        notes.push(format!("hint: {hint}"));
    }

    CsDiag::warning()
        .with_code(compiler_warning_code(cw))
        .with_message(&cw.message)
        .with_labels(labels)
        .with_notes(notes)
}

/// Finds the source entry named `file` and converts a 1-based line / code-point column into a
/// byte range covering the character at that position.
fn locate_in_index(
    index: &SourceIndex,
    file: &str,
    line: usize,
    column: usize,
) -> Option<(u64, Range<usize>)> {
    let (key, entry) = index
        .files
        .iter()
        .filter(|(_, e)| e.name == file)
        .min_by_key(|(k, _)| **k)?;
    let src = entry.content.as_str();
    let line_start = line_starts(src).nth(line.checked_sub(1)?)?;
    let rest = src.get(line_start..)?;
    let line_text = &rest[..rest.find('\n').unwrap_or(rest.len())];
    let mut chars = line_text.char_indices().skip(column.saturating_sub(1));
    let start = chars.next().map_or(line_text.len(), |(i, _)| i);
    let end = chars.next().map_or(line_text.len(), |(i, _)| i);
    Some((*key, line_start + start..line_start + end))
}

fn write_short_compiler_warning(
    dest: &mut dyn WriteColor,
    report: &Report,
    cw: &CompilerWarning,
) -> Result<(), String> {
    match &cw.location {
        Some(loc) => write!(dest, "{}:{}:{}: ", loc.file, loc.line, loc.column),
        None => write!(dest, "{}: ", report.input),
    }
    .map_err(|e| e.to_string())?;
    let mut spec = ColorSpec::new();
    spec.set_fg(Some(Color::Yellow)).set_bold(true);
    let _ = dest.set_color(&spec);
    write!(dest, "warning[{}]", compiler_warning_code(cw)).map_err(|e| e.to_string())?;
    let _ = dest.reset();
    writeln!(dest, ": {}", cw.message).map_err(|e| e.to_string())
}

fn write_report_note(
    dest: &mut dyn WriteColor,
    report: &Report,
    note: &str,
    short: bool,
) -> Result<(), String> {
    if short {
        write!(dest, "{}: ", report.input).map_err(|e| e.to_string())?;
    }
    let mut spec = ColorSpec::new();
    spec.set_fg(Some(Color::Cyan)).set_bold(true);
    let _ = dest.set_color(&spec);
    write!(dest, "note").map_err(|e| e.to_string())?;
    let _ = dest.reset();
    writeln!(dest, ": {note}").map_err(|e| e.to_string())
}

fn to_codespan_diagnostic(diag: &Diagnostic, index: &SourceIndex) -> CsDiag<u64> {
    let base = match diag.severity {
        Severity::Error => CsDiag::error(),
        Severity::Warn => CsDiag::warning(),
        Severity::Off => CsDiag::note(),
    };

    let mut notes = diag.notes.clone();
    let mut labels = Vec::new();

    if let Some(loc) = &diag.location {
        if let Some(entry) = index.get(loc.file_id_key) {
            let len = entry.content.len();
            let start = loc.byte_range.start.min(len);
            let end = loc.byte_range.end.min(len).max(start);
            labels.push(Label::primary(loc.file_id_key, start..end));
        } else {
            notes.insert(
                0,
                format!("location: {}:{}:{}", loc.file, loc.line, loc.column),
            );
        }
    } else {
        notes.insert(0, format!("location: page {} (no source span)", diag.page));
    }

    if let Some(hint) = &diag.hint {
        notes.push(format!("hint: {hint}"));
    }

    base.with_code(diag.rule.as_str())
        .with_message(&diag.message)
        .with_labels(labels)
        .with_notes(notes)
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

/// Status of a report summary line.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum SummaryStatus {
    /// Green `ok:` — clean pass without warnings, font warnings, truncation or report notes.
    Ok,
    /// Yellow `checked:` — passed (non-strict) but with warnings, font warnings, truncation
    /// or report notes (e.g. an empty `--font-path` or 0 laid-out text runs).
    Checked,
    /// Red `failed:`.
    Failed,
}

fn summary_status(report: &Report) -> SummaryStatus {
    if !report.ok {
        SummaryStatus::Failed
    } else if report.errors == 0
        && report.warnings == 0
        && report.font_warnings == 0
        && !report.truncated
        && report.notes.is_empty()
    {
        SummaryStatus::Ok
    } else {
        SummaryStatus::Checked
    }
}

fn write_summary_line(dest: &mut dyn WriteColor, report: &Report) -> Result<(), String> {
    let status = summary_status(report);
    let (label, color) = match status {
        SummaryStatus::Ok => ("ok", Color::Green),
        SummaryStatus::Checked => ("checked", Color::Yellow),
        SummaryStatus::Failed => ("failed", Color::Red),
    };

    let page_word = if report.pages == 1 { "page" } else { "pages" };
    let pages_part = if report.checked_pages != report.pages {
        format!(
            "{} of {} {page_word} checked",
            report.checked_pages, report.pages
        )
    } else {
        format!("{} {page_word}", report.pages)
    };

    let mut extras = Vec::new();
    if !report.compiler_warnings.is_empty() {
        extras.push(plural(report.compiler_warnings.len(), "compiler warning"));
    }
    if report.font_warnings > 0 {
        extras.push(plural(report.font_warnings, "font warning"));
    }
    if report.truncated {
        extras.push("incomplete (truncated)".to_string());
    }

    let mut spec = ColorSpec::new();
    spec.set_fg(Some(color)).set_bold(true);
    let _ = dest.set_color(&spec);
    write!(dest, "{label}").map_err(|e| e.to_string())?;
    let _ = dest.reset();

    let line = if status == SummaryStatus::Ok {
        let mut tail = String::new();
        if report.suppressed > 0 {
            tail.push_str(&format!(", {} suppressed", report.suppressed));
        }
        for extra in &extras {
            tail.push_str(&format!(", {extra}"));
        }
        format!(
            ": {} ({pages_part}, {:.1}ms{tail})",
            report.input, report.duration_ms
        )
    } else {
        let mut counts = vec![
            plural(report.errors, "error"),
            plural(report.warnings, "warning"),
            format!("{} suppressed", report.suppressed),
        ];
        counts.extend(extras);
        format!(
            ": {} ({pages_part}, {:.1}ms) — {}",
            report.input,
            report.duration_ms,
            counts.join(", ")
        )
    };
    writeln!(dest, "{line}").map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use codespan_reporting::term::termcolor::NoColor;

    use super::*;
    use crate::model::{CompilerWarningLocation, RuleId, SourceLocation, SpanOrigin};

    const SRC: &str = "#set page(width: 10cm)\n#text(font: \"NonexistentF0nt\")[Missing]\n";

    fn report() -> Report {
        let mut source_index = SourceIndex::default();
        source_index.insert(7, "main.typ".to_string(), SRC.to_string());
        Report {
            input: "docs/main.typ".to_string(),
            root_dir: PathBuf::from("/repo/docs"),
            pages: 1,
            checked_pages: 1,
            total_text_runs: 1,
            font_warnings: 0,
            truncated: false,
            notes: Vec::new(),
            ok: true,
            errors: 0,
            warnings: 0,
            suppressed: 0,
            duration_ms: 1.25,
            compiler_warnings: Vec::new(),
            diagnostics: Vec::new(),
            source_index,
        }
    }

    fn font_warning(location: Option<CompilerWarningLocation>) -> CompilerWarning {
        CompilerWarning {
            message: "unknown font family: nonexistentf0nt".to_string(),
            kind: CompilerWarningKind::UnknownFontFamily,
            font_family: Some("nonexistentf0nt".to_string()),
            location,
            hints: vec!["check the spelling of the font family".to_string()],
        }
    }

    fn other_warning() -> CompilerWarning {
        CompilerWarning {
            message: "`foo` is deprecated".to_string(),
            kind: CompilerWarningKind::Other,
            font_family: None,
            location: None,
            hints: Vec::new(),
        }
    }

    fn cw_loc(file: &str) -> CompilerWarningLocation {
        CompilerWarningLocation {
            file: file.to_string(),
            line: 2,
            column: 13,
            origin: SpanOrigin::Project,
        }
    }

    fn render(reports: &[Report], short: bool) -> String {
        let mut buf = NoColor::new(Vec::new());
        write_reports(reports, short, &mut buf).unwrap();
        String::from_utf8(buf.into_inner()).unwrap()
    }

    #[test]
    fn clean_report_prints_green_ok() {
        let out = render(&[report()], false);
        assert_eq!(out, "ok: docs/main.typ (1 page, 1.2ms)\n");
        assert_eq!(render(&[report()], true), "");
    }

    #[test]
    fn pretty_renders_compiler_warnings_with_source_and_hints() {
        let mut r = report();
        r.compiler_warnings = vec![font_warning(Some(cw_loc("main.typ"))), other_warning()];
        let out = render(&[r], false);
        assert!(out.contains("warning[typst/font]: unknown font family: nonexistentf0nt"));
        assert!(out.contains("main.typ:2:13"), "{out}");
        assert!(out.contains("NonexistentF0nt"));
        assert!(out.contains("hint: check the spelling of the font family"));
        assert!(out.contains("warning[typst/compiler]: `foo` is deprecated"));
        assert!(out.contains("location: docs/main.typ (no source span)"));
        assert!(out.contains("ok: docs/main.typ (1 page, 1.2ms, 2 compiler warnings)"));
    }

    #[test]
    fn pretty_falls_back_to_location_note_without_source() {
        let mut r = report();
        r.compiler_warnings = vec![font_warning(Some(cw_loc("other.typ")))];
        let out = render(&[r], false);
        assert!(out.contains("warning[typst/font]"));
        assert!(out.contains("location: other.typ:2:13"));
    }

    #[test]
    fn locate_in_index_maps_code_point_columns() {
        let mut index = SourceIndex::default();
        index.insert(3, "a.typ".to_string(), "x\n😀é b\n".to_string());
        // Column 3 on line 2 is the space after `😀é` (4 + 2 bytes into the line).
        assert_eq!(locate_in_index(&index, "a.typ", 2, 3), Some((3, 8..9)));
        assert_eq!(locate_in_index(&index, "a.typ", 9, 1), None);
        assert_eq!(locate_in_index(&index, "missing.typ", 1, 1), None);
    }

    #[test]
    fn short_mode_never_silent_with_compiler_warnings_and_notes() {
        let mut r = report();
        r.compiler_warnings = vec![font_warning(Some(cw_loc("main.typ"))), other_warning()];
        r.notes = vec!["rule output truncated".to_string()];
        let out = render(&[r], true);
        assert_eq!(
            out,
            "main.typ:2:13: warning[typst/font]: unknown font family: nonexistentf0nt\n\
             docs/main.typ: warning[typst/compiler]: `foo` is deprecated\n\
             docs/main.typ: note: rule output truncated\n"
        );
    }

    #[test]
    fn font_warning_or_truncation_prints_checked_not_ok() {
        let mut r = report();
        r.compiler_warnings = vec![font_warning(None)];
        r.font_warnings = 1;
        let out = render(&[r.clone()], false);
        assert!(!out.contains("ok:"), "{out}");
        assert!(out.contains(
            "checked: docs/main.typ (1 page, 1.2ms) — 0 errors, 0 warnings, 0 suppressed, \
             1 compiler warning, 1 font warning"
        ));

        r.compiler_warnings.clear();
        r.font_warnings = 0;
        r.truncated = true;
        r.notes = vec!["layout/text-overlap: page 1 truncated".to_string()];
        let out = render(&[r], false);
        assert!(out.contains("note: layout/text-overlap: page 1 truncated\n"));
        assert!(out.contains("checked: docs/main.typ"));
        assert!(out.contains("incomplete (truncated)"));
        assert!(!out.contains("ok:"));
    }

    #[test]
    fn warnings_print_checked_and_failure_prints_failed() {
        let mut r = report();
        r.warnings = 1;
        assert!(render(&[r.clone()], false).starts_with("checked: "));

        r.ok = false;
        r.errors = 1;
        r.diagnostics = vec![Diagnostic {
            rule: RuleId::LayoutBoxOverflow,
            severity: Severity::Error,
            page: 1,
            message: "text overflows its box".to_string(),
            location: Some(SourceLocation {
                file: "main.typ".to_string(),
                file_id_key: 7,
                line: 1,
                column: 1,
                byte_range: 0..4,
                origin: SpanOrigin::Project,
            }),
            related_locations: Vec::new(),
            notes: Vec::new(),
            hint: None,
            metrics: serde_json::Value::Null,
        }];
        let out = render(&[r.clone()], false);
        assert!(out.contains("error[layout/box-overflow]: text overflows its box"));
        assert!(
            out.contains(
                "failed: docs/main.typ (1 page, 1.2ms) — 1 error, 1 warning, 0 suppressed"
            )
        );
        let short = render(&[r], true);
        assert!(short.contains("main.typ:1:1: error[layout/box-overflow]"));
    }

    #[test]
    fn report_notes_alone_print_checked_not_ok() {
        let mut r = report();
        r.notes = vec!["font path `/tmp/empty` contains no loadable fonts".to_string()];
        assert_eq!(summary_status(&r), SummaryStatus::Checked);
        let out = render(&[r], false);
        assert!(
            out.contains("note: font path `/tmp/empty` contains no loadable fonts\n"),
            "{out}"
        );
        assert!(
            out.contains(
                "checked: docs/main.typ (1 page, 1.2ms) — 0 errors, 0 warnings, 0 suppressed"
            ),
            "{out}"
        );
        assert!(!out.contains("ok:"), "{out}");

        // Without notes the same report is a clean green `ok:`.
        assert_eq!(summary_status(&report()), SummaryStatus::Ok);
    }

    #[test]
    fn summary_shows_checked_pages() {
        let mut r = report();
        r.checked_pages = 0;
        let out = render(&[r.clone()], false);
        assert_eq!(out, "ok: docs/main.typ (0 of 1 page checked, 1.2ms)\n");

        r.pages = 5;
        r.checked_pages = 2;
        r.suppressed = 3;
        let out = render(&[r], false);
        assert_eq!(
            out,
            "ok: docs/main.typ (2 of 5 pages checked, 1.2ms, 3 suppressed)\n"
        );
    }
}
