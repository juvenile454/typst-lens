pub mod cli;
pub mod config;
pub mod extract;
pub mod ignore;
pub mod model;
pub mod output;
pub mod rules;
pub mod world;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use typst::diag::{SourceDiagnostic, Warned};
use typst::syntax::{SyntaxKind, SyntaxNode, VirtualRoot, ast};
use typst_kit::diagnostics::termcolor::{ColorChoice as TermColorChoice, StandardStream};
use typst_kit::fonts::FontStore;
use typst_layout::PagedDocument;

use crate::cli::ColorChoice;
use crate::config::{CONFIG_FILE_NAME, EffectiveConfig, STARTER_CONFIG};
use crate::extract::extract_document;
use crate::ignore::{IgnoreWarning, SuppressionSet};
use crate::model::{CompilerWarningKind, Diagnostic, Report, Severity, SourceLocation, SpanOrigin};
use crate::world::{LensWorld, WorldOptions};

/// Errors that prevent a preflight check from completing (exit code 2).
#[derive(Debug)]
pub enum RunError {
    /// Invalid CLI arguments, configuration, or I/O error.
    Message(String),
    /// Typst compilation failed; diagnostics are preserved for pretty printing.
    CompileFailed {
        world: Box<LensWorld>,
        errors: Vec<SourceDiagnostic>,
        warnings: Vec<SourceDiagnostic>,
    },
}

impl From<String> for RunError {
    fn from(value: String) -> Self {
        Self::Message(value)
    }
}

/// Complete output of [`check_file`], including any non-fatal ignore-comment warnings.
#[derive(Debug)]
pub struct CheckOutcome {
    pub report: Report,
    pub ignore_warnings: Vec<IgnoreWarning>,
}

/// Resolves our CLI `--color` choice + `NO_COLOR` environment variable into `termcolor::ColorChoice`.
pub fn resolve_term_color(choice: ColorChoice, is_tty: bool) -> TermColorChoice {
    match choice {
        ColorChoice::Always => TermColorChoice::Always,
        ColorChoice::Never => TermColorChoice::Never,
        ColorChoice::Auto => {
            if std::env::var_os("NO_COLOR").is_some() || !is_tty {
                TermColorChoice::Never
            } else {
                TermColorChoice::Auto
            }
        }
    }
}

/// Prints a [`RunError`] cleanly to `stderr` using `codespan-reporting` when compiler
/// diagnostics are available.
pub fn print_run_error(err: &RunError, color: ColorChoice, short: bool) {
    let is_tty = std::io::IsTerminal::is_terminal(&std::io::stderr());
    let mut stderr = StandardStream::stderr(resolve_term_color(color, is_tty));
    match err {
        RunError::Message(msg) => {
            eprintln!("error: {msg}");
        }
        RunError::CompileFailed {
            world,
            errors,
            warnings,
        } => {
            let mut all = Vec::with_capacity(warnings.len() + errors.len());
            all.extend_from_slice(warnings);
            all.extend_from_slice(errors);
            if let Err(fmt_err) = world.emit_compiler_diagnostics(&mut stderr, &all, short) {
                eprintln!("error: {fmt_err}");
                for diag in &all {
                    eprintln!("error: {}", diag.message);
                }
            }
        }
    }
}

/// Compiles, extracts, lints, suppresses, and sorts diagnostics for a single Typst file.
pub fn check_file(
    input: &Path,
    world_opts: &WorldOptions,
    config: &EffectiveConfig,
    fonts: Arc<FontStore>,
) -> Result<CheckOutcome, RunError> {
    let started = Instant::now();
    // `FontBook` keys families lowercased; `select_family` is an exact lookup.
    let default_font_available = fonts
        .book()
        .select_family("libertinus serif")
        .next()
        .is_some();
    let mut world = LensWorld::new(input, world_opts, fonts)?;

    let Warned { output, warnings } = typst::compile::<PagedDocument>(&world);
    let doc = match output {
        Ok(doc) => doc,
        Err(errors) => {
            return Err(RunError::CompileFailed {
                world: Box::new(world),
                errors: errors.into_iter().collect(),
                warnings: warnings.into_iter().collect(),
            });
        }
    };

    let compiler_warnings = world.convert_compiler_warnings(&warnings);
    let pages = extract_document(&world, &doc);
    let page_count = pages.len();

    // An explicit `--pages` selection that matches nothing is a usage error (exit 2).
    // Pages skipped via `[ignore].pages` are a deliberate choice and stay exit 0.
    if !config.page_filter.is_empty() {
        let matched = (1..=page_count)
            .filter(|&p| config.page_filter.matches(p))
            .count();
        if matched == 0 {
            return Err(RunError::Message(format!(
                "--pages selection matched 0 pages (document has {} page{})",
                page_count,
                plural_s(page_count)
            )));
        }
    }

    let checked_pages = pages
        .iter()
        .filter(|p| config.should_check_page(p.page_number))
        .count();
    let total_text_runs: usize = pages
        .iter()
        .filter(|p| config.should_check_page(p.page_number))
        .map(|p| p.texts.len())
        .sum();

    // Parse AST inline ignore comments & build Typst-free source index from all loaded sources.
    // The same pass collects the AST facts for the K1 text-loss signal.
    let mut suppressions = SuppressionSet::default();
    let mut source_index = crate::model::SourceIndex::default();
    let mut source_has_text = false;
    let mut sets_top_level_font = false;
    let mut disables_fallback = false;
    for (id, src) in world.loaded_sources() {
        let key = world.file_id_key(id);
        let name = world.format_file_id(id);
        suppressions.add_source(key, &name, &src);
        source_index.insert(key, name, src.text().to_string());

        let is_project = !matches!(id.root(), VirtualRoot::Package(_));
        if is_project && !source_has_text {
            source_has_text = source_has_text_tokens(src.root());
        }
        // Only unscoped project-level font settings cover default-styled text; scoped
        // `#[#set text(font: ..)]` blocks and package internals do not.
        if is_project && !sets_top_level_font {
            sets_top_level_font = source_sets_top_level_font(src.root());
        }
        if !disables_fallback {
            disables_fallback = source_disables_fallback(src.root());
        }
    }
    // Text produced by code (`#lorem(..)`, `#heading("..")`, `#text("..")`) has no markup
    // `Text` token; with `fallback: false` it can vanish silently, so treat it as text.
    let expects_text = source_has_text || disables_fallback;

    // `[ignore].files` matches the Typst-root-relative path and, when a config file was
    // loaded, the path relative to the directory containing `typst-lens.toml`.
    let is_loc_file_ignored = |loc: &SourceLocation| -> bool {
        let config_rel = config.config_dir.as_ref().and_then(|cfg_dir| {
            let abs_path = world.project_file_path(loc.file_id_key)?;
            relative_slash_path(&abs_path, cfg_dir)
        });
        config.is_file_ignored_rel(&loc.file, config_rel.as_deref())
    };
    let is_suppressed = |diag: &Diagnostic| -> bool {
        let primary_file_ignored = diag.location.as_ref().is_some_and(&is_loc_file_ignored);
        // Package files can never file-suppress findings that also involve project code.
        let related_file_ignored = diag
            .related_locations
            .iter()
            .any(|loc| loc.origin == SpanOrigin::Project && is_loc_file_ignored(loc));
        primary_file_ignored || related_file_ignored || suppressions.is_suppressed(diag)
    };

    // `run_all_filtered` applies `is_suppressed` to every rule (before per-page limits).
    let run = rules::run_all_filtered(&pages, config, &is_suppressed);
    let mut diagnostics = run.diagnostics;
    let suppressed = run.suppressed_in_rule;
    let truncated = run.truncated;
    let mut notes = run.truncation_notes;

    // Signal A: Typst `unknown font family` warnings that are not explicitly allowed.
    let mut font_warnings = compiler_warnings
        .iter()
        .filter(|w| {
            w.kind == CompilerWarningKind::UnknownFontFamily
                && !w
                    .font_family
                    .as_deref()
                    .is_some_and(|f| config.is_font_warning_allowed(f))
        })
        .count();

    // Signal B: the default font is missing and/or no text was laid out at all.
    if !default_font_available
        && !sets_top_level_font
        && !config.is_font_warning_allowed("Libertinus Serif")
        && (expects_text || total_text_runs > 0)
    {
        font_warnings += 1;
        notes.push(
            "default Typst font family \"Libertinus Serif\" is not available in the configured \
             font sources; default-styled text may fall back or disappear"
                .to_string(),
        );
    }
    if total_text_runs == 0 && checked_pages > 0 && expects_text {
        notes.push(format!(
            "document produced 0 laid-out text runs across {} checked page{} despite text in \
             source; check font configuration and fallback settings",
            checked_pages,
            plural_s(checked_pages)
        ));
        // Catches e.g. `#set text(font: "DejaVu Sans", fallback: false)` or pure CJK text
        // without a covering font, where Typst emits no compiler warning.
        if !default_font_available && font_warnings == 0 {
            font_warnings += 1;
        }
    }

    // Deterministic ordering for reproducible snapshots and CI output.
    diagnostics.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));

    let errors = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warn_count = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warn)
        .count();
    let ok =
        errors == 0 && (!config.strict || (warn_count == 0 && font_warnings == 0 && !truncated));
    let duration_ms = started.elapsed().as_secs_f64() * 1000.0;

    let report = Report {
        input: input.display().to_string(),
        root_dir: world.root_dir().to_path_buf(),
        pages: page_count,
        checked_pages,
        total_text_runs,
        font_warnings,
        truncated,
        notes,
        ok,
        errors,
        warnings: warn_count,
        suppressed,
        duration_ms,
        compiler_warnings,
        diagnostics,
        source_index,
    };

    Ok(CheckOutcome {
        report,
        ignore_warnings: suppressions.warnings,
    })
}

/// Writes the starter `typst-lens.toml` file into `dir`.
pub fn init_config(dir: &Path, force: bool) -> Result<std::path::PathBuf, String> {
    let target = dir.join(CONFIG_FILE_NAME);
    if target.exists() && !force {
        return Err(format!(
            "`{}` already exists (pass `--force` to overwrite)",
            target.display()
        ));
    }
    fs::write(&target, STARTER_CONFIG)
        .map_err(|e| format!("failed to write `{}`: {e}", target.display()))?;
    Ok(target)
}

fn plural_s(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// Returns `abs_path` relative to `base` with `/` separators, or `None` if `abs_path` is
/// not strictly inside `base`.
fn relative_slash_path(abs_path: &Path, base: &Path) -> Option<String> {
    let rel: PathBuf = abs_path.strip_prefix(base).ok()?.to_path_buf();
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// Whether the syntax tree contains at least one markup `Text` token with non-whitespace
/// content (i.e. text the user expects to be laid out).
fn source_has_text_tokens(root: &SyntaxNode) -> bool {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if node.kind() == SyntaxKind::Text && !node.leaf_text().trim().is_empty() {
            return true;
        }
        stack.extend(node.children());
    }
    false
}

/// Whether a set rule targets `text` and sets a named `font` argument.
fn is_set_text_font(rule: ast::SetRule) -> bool {
    is_text_ident(rule.target())
        && rule
            .args()
            .items()
            .any(|arg| matches!(arg, ast::Arg::Named(named) if named.name().as_str() == "font"))
}

fn is_text_ident(expr: ast::Expr) -> bool {
    matches!(expr, ast::Expr::Ident(ident) if ident.as_str() == "text")
}

/// Whether the document root contains an **unscoped** `set text(font: ..)` rule, i.e. a
/// set rule that is a direct child of the root markup (`#set text(font: ..)`), or the
/// equivalent selector-less `#show: set text(font: ..)`.
///
/// Set rules nested in content blocks (`#[#set text(font: ..) ..]`), code blocks,
/// selector show rules (`#show heading: set text(font: ..)`), conditionals, loops or
/// function calls only style part of the document and are ignored.
fn source_sets_top_level_font(root: &SyntaxNode) -> bool {
    root.children().any(|node| match node.kind() {
        SyntaxKind::SetRule => node.cast::<ast::SetRule>().is_some_and(is_set_text_font),
        SyntaxKind::ShowRule => node.cast::<ast::ShowRule>().is_some_and(|show| {
            show.selector().is_none()
                && matches!(show.transform(), ast::Expr::SetRule(rule) if is_set_text_font(rule))
        }),
        _ => false,
    })
}

/// Whether the syntax tree contains a `set text(..)` rule or a `text(..)` call with the
/// named argument `fallback: false` (anywhere, including nested or scoped occurrences).
fn source_disables_fallback(root: &SyntaxNode) -> bool {
    let has_fallback_false = |args: ast::Args| {
        args.items().any(|arg| {
            matches!(
                arg,
                ast::Arg::Named(named)
                    if named.name().as_str() == "fallback"
                        && matches!(named.expr(), ast::Expr::Bool(b) if !b.get())
            )
        })
    };
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let hit = match node.kind() {
            SyntaxKind::SetRule => node.cast::<ast::SetRule>().is_some_and(|rule| {
                is_text_ident(rule.target()) && has_fallback_false(rule.args())
            }),
            SyntaxKind::FuncCall => node.cast::<ast::FuncCall>().is_some_and(|call| {
                is_text_ident(call.callee()) && has_fallback_false(call.args())
            }),
            _ => false,
        };
        if hit {
            return true;
        }
        stack.extend(node.children());
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markup(text: &str) -> SyntaxNode {
        typst::syntax::parse(text)
    }

    #[test]
    fn detects_non_empty_text_tokens() {
        assert!(source_has_text_tokens(&markup("Hello world")));
        assert!(source_has_text_tokens(&markup("= Heading")));
        assert!(source_has_text_tokens(&markup("#block[inner text]")));
        assert!(source_has_text_tokens(&markup("你好世界")));
        assert!(source_has_text_tokens(&markup(
            "#set text(font: \"DejaVu Sans\")\nBody"
        )));
    }

    #[test]
    fn ignores_sources_without_text_tokens() {
        assert!(!source_has_text_tokens(&markup("")));
        assert!(!source_has_text_tokens(&markup("   \n\n  ")));
        assert!(!source_has_text_tokens(&markup(
            "#set page(width: 10cm)\n#rect(width: 2cm, fill: red)"
        )));
        assert!(!source_has_text_tokens(&markup(
            "// only a comment\n/* block */"
        )));
        assert!(!source_has_text_tokens(&markup("#let x = \"string\"")));
    }

    #[test]
    fn detects_top_level_set_text_font() {
        assert!(source_sets_top_level_font(&markup(
            "#set text(font: \"DejaVu Sans\")"
        )));
        assert!(source_sets_top_level_font(&markup(
            "= Title\n#set text(size: 12pt, font: (\"Noto Sans\", \"DejaVu Sans\"), fallback: false)\nBody"
        )));
        assert!(source_sets_top_level_font(&markup(
            "#set text(font: \"DejaVu Sans Mono\", fallback: false)\nHello"
        )));
        // Selector-less show-set is equivalent to an unscoped set rule.
        assert!(source_sets_top_level_font(&markup(
            "#show: set text(font: \"X\")"
        )));
    }

    #[test]
    fn ignores_scoped_or_unrelated_font_settings() {
        // Scoped content block: only styles `OK`, not the rest of the document.
        assert!(!source_sets_top_level_font(&markup(
            "#[#set text(font: \"DejaVu Sans Mono\")\nOK]\n#set text(fallback: false)\nPlain default text"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#[#set text(font: \"X\"); scoped]"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#{ set text(font: \"X\") }"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#show heading: set text(font: \"DejaVu Sans\")"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#show heading: it => { set text(font: \"DejaVu Sans\"); it }"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#if true { set text(font: \"X\") }"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#for i in range(2) { set text(font: \"X\") }"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#block[#set text(font: \"X\")\ninner]"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#text(font: \"DejaVu Sans\")[inline]"
        )));
        assert!(!source_sets_top_level_font(&markup("Hello")));
        assert!(!source_sets_top_level_font(&markup(
            "#set text(size: 12pt)"
        )));
        assert!(!source_sets_top_level_font(&markup(
            "#set par(justify: true)"
        )));
        assert!(!source_sets_top_level_font(&markup("font: text")));
        assert!(!source_sets_top_level_font(&markup("#let font = \"X\"")));
    }

    #[test]
    fn detects_fallback_false() {
        assert!(source_disables_fallback(&markup(
            "#set text(fallback: false)\n#lorem(20)"
        )));
        assert!(source_disables_fallback(&markup(
            "#set text(font: \"DejaVu Sans Mono\", fallback: false)\nHello"
        )));
        assert!(source_disables_fallback(&markup(
            "#text(fallback: false)[#\"\\u{1F680}\"]"
        )));
        assert!(source_disables_fallback(&markup(
            "#[#set text(fallback: false)\nscoped]"
        )));
        assert!(source_disables_fallback(&markup(
            "#show heading: it => { set text(fallback: false); it }"
        )));
        assert!(source_disables_fallback(&markup(
            "#let x = text(\"Hello\", fallback: false)"
        )));
    }

    #[test]
    fn ignores_fallback_true_and_unrelated_arguments() {
        assert!(!source_disables_fallback(&markup("Hello")));
        assert!(!source_disables_fallback(&markup("#lorem(20)")));
        assert!(!source_disables_fallback(&markup(
            "#set text(fallback: true)"
        )));
        assert!(!source_disables_fallback(&markup(
            "#set text(font: \"X\", size: 12pt)"
        )));
        assert!(!source_disables_fallback(&markup(
            "#let fb = false\n#set text(fallback: fb)"
        )));
        assert!(!source_disables_fallback(&markup(
            "#set par(fallback: false)"
        )));
        assert!(!source_disables_fallback(&markup("#box(fallback: false)")));
        assert!(!source_disables_fallback(&markup("fallback: false")));
    }

    #[test]
    fn relative_slash_path_strips_base() {
        let base = Path::new("/proj/cfg");
        assert_eq!(
            relative_slash_path(Path::new("/proj/cfg/generated/one.typ"), base).as_deref(),
            Some("generated/one.typ")
        );
        assert_eq!(
            relative_slash_path(Path::new("/proj/cfg/main.typ"), base).as_deref(),
            Some("main.typ")
        );
        assert_eq!(
            relative_slash_path(Path::new("/other/main.typ"), base),
            None
        );
        assert_eq!(relative_slash_path(Path::new("/proj/cfg"), base), None);
        assert_eq!(
            relative_slash_path(Path::new("/proj/cfgx/a.typ"), base),
            None
        );
    }
}
