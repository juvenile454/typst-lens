use std::io::Write;
use std::path::{Component, Path, PathBuf, Prefix};

use serde::Serialize;

use crate::model::{
    CompilerWarning, CompilerWarningKind, Diagnostic, Report, Severity, SourceLocation, SpanOrigin,
};
use crate::rules::all_rule_metadata;

pub const SARIF_SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";
pub const SARIF_VERSION: &str = "2.1.0";

/// OASIS SARIF 2.1.0 §3.14.27: Typst reports columns as Unicode code points.
pub const SARIF_COLUMN_KIND: &str = "unicodeCodePoints";

/// Notification descriptor for font problems that may cause lost or substituted text.
pub const NOTIFICATION_FONT_WARNING: &str = "typst-lens/font-warning";
/// Notification descriptor for non-font Typst compiler warnings.
pub const NOTIFICATION_COMPILER_WARNING: &str = "typst-lens/compiler-warning";
/// Notification descriptor for incomplete checks (e.g. truncated rule output).
pub const NOTIFICATION_INCOMPLETE_CHECK: &str = "typst-lens/incomplete-check";

const RELATED_LOCATION_MESSAGE: &str = "related overlapping text location";

#[derive(Serialize)]
struct SarifLog {
    #[serde(rename = "$schema")]
    schema: &'static str,
    version: &'static str,
    runs: Vec<SarifRun>,
}

#[derive(Serialize)]
struct SarifRun {
    tool: SarifTool,
    invocations: Vec<SarifInvocation>,
    #[serde(rename = "columnKind")]
    column_kind: &'static str,
    results: Vec<SarifResult>,
}

#[derive(Serialize)]
struct SarifTool {
    driver: SarifDriver,
}

#[derive(Serialize)]
struct SarifDriver {
    name: &'static str,
    version: &'static str,
    #[serde(rename = "informationUri")]
    information_uri: &'static str,
    rules: Vec<SarifRule>,
}

#[derive(Serialize)]
struct SarifRule {
    id: &'static str,
    #[serde(rename = "shortDescription")]
    short_description: SarifMessage,
    #[serde(rename = "fullDescription")]
    full_description: SarifMessage,
    #[serde(rename = "defaultConfiguration")]
    default_configuration: SarifRuleConfig,
}

#[derive(Serialize)]
struct SarifRuleConfig {
    level: &'static str,
}

#[derive(Serialize)]
struct SarifMessage {
    text: String,
}

#[derive(Serialize)]
struct SarifInvocation {
    #[serde(rename = "executionSuccessful")]
    execution_successful: bool,
    #[serde(rename = "exitCode")]
    exit_code: i32,
    #[serde(
        rename = "toolExecutionNotifications",
        skip_serializing_if = "Vec::is_empty"
    )]
    tool_execution_notifications: Vec<SarifNotification>,
}

#[derive(Serialize)]
struct SarifNotification {
    level: &'static str,
    descriptor: SarifDescriptorReference,
    message: SarifMessage,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    locations: Vec<SarifLocation>,
}

#[derive(Serialize)]
struct SarifDescriptorReference {
    id: &'static str,
}

#[derive(Serialize)]
struct SarifResult {
    #[serde(rename = "ruleId")]
    rule_id: &'static str,
    level: &'static str,
    message: SarifMessage,
    locations: Vec<SarifLocation>,
    #[serde(rename = "relatedLocations", skip_serializing_if = "Vec::is_empty")]
    related_locations: Vec<SarifRelatedLocation>,
}

#[derive(Serialize)]
struct SarifLocation {
    #[serde(rename = "physicalLocation")]
    physical_location: SarifPhysicalLocation,
}

#[derive(Serialize)]
struct SarifRelatedLocation {
    id: usize,
    #[serde(rename = "physicalLocation")]
    physical_location: SarifPhysicalLocation,
    message: SarifMessage,
}

#[derive(Serialize)]
struct SarifPhysicalLocation {
    #[serde(rename = "artifactLocation")]
    artifact_location: SarifArtifactLocation,
    #[serde(skip_serializing_if = "Option::is_none")]
    region: Option<SarifRegion>,
}

#[derive(Serialize)]
struct SarifArtifactLocation {
    uri: String,
}

#[derive(Serialize)]
struct SarifRegion {
    #[serde(rename = "startLine")]
    start_line: usize,
    #[serde(rename = "startColumn")]
    start_column: usize,
}

/// Per-report URI resolution context.
struct UriContext<'a> {
    root_dir: &'a Path,
    cwd: Option<&'a Path>,
    /// Percent-encoded URI of the checked input document (package/detached anchor).
    fallback_uri: String,
}

impl UriContext<'_> {
    fn project_uri(&self, file: &str) -> String {
        relative_or_file_uri(&self.root_dir.join(file), self.cwd)
    }
}

/// Writes a SARIF 2.1.0 log compatible with GitHub Code Scanning.
pub fn write_sarif(reports: &[Report], out: &mut dyn Write) -> Result<(), String> {
    let cwd = std::env::current_dir()
        .ok()
        .map(|c| c.canonicalize().unwrap_or(c));
    write_sarif_with_cwd(reports, cwd.as_deref(), out)
}

/// Writes a SARIF 2.1.0 log, resolving all URIs against the given working directory.
fn write_sarif_with_cwd(
    reports: &[Report],
    cwd: Option<&Path>,
    out: &mut dyn Write,
) -> Result<(), String> {
    let log = build_log(reports, cwd);
    serde_json::to_writer_pretty(&mut *out, &log)
        .map_err(|e| format!("failed to serialize SARIF log: {e}"))?;
    writeln!(out).map_err(|e| e.to_string())
}

fn build_log(reports: &[Report], cwd: Option<&Path>) -> SarifLog {
    let rules = all_rule_metadata()
        .into_iter()
        .map(|meta| SarifRule {
            id: meta.id.as_str(),
            short_description: SarifMessage {
                text: meta.summary.to_string(),
            },
            full_description: SarifMessage {
                text: meta.description.to_string(),
            },
            default_configuration: SarifRuleConfig {
                level: severity_to_sarif_level(meta.default_severity),
            },
        })
        .collect();

    let mut results = Vec::new();
    let mut notifications = Vec::new();
    for report in reports {
        let ctx = UriContext {
            root_dir: &report.root_dir,
            cwd,
            fallback_uri: input_uri(&report.input, cwd),
        };
        for diag in &report.diagnostics {
            results.push(build_result(diag, &ctx));
        }
        notifications.extend(build_notifications(report, &ctx));
    }

    SarifLog {
        schema: SARIF_SCHEMA,
        version: SARIF_VERSION,
        runs: vec![SarifRun {
            tool: SarifTool {
                driver: SarifDriver {
                    name: "typst-lens",
                    version: env!("CARGO_PKG_VERSION"),
                    information_uri: "https://github.com/juvenile454/typst-lens",
                    rules,
                },
            },
            invocations: vec![SarifInvocation {
                // Per OASIS SARIF 2.1.0 §3.20.14, `executionSuccessful` indicates that the
                // analysis tool ran to completion (not that zero findings were detected).
                // Exit code 0 vs 1 is reported via `exitCode` (§3.20.15).
                execution_successful: true,
                exit_code: if reports.iter().all(|r| r.ok) { 0 } else { 1 },
                tool_execution_notifications: notifications,
            }],
            column_kind: SARIF_COLUMN_KIND,
            results,
        }],
    }
}

fn build_result(diag: &Diagnostic, ctx: &UriContext<'_>) -> SarifResult {
    let (physical_location, pkg_origin_note) = match &diag.location {
        Some(loc) if loc.origin == SpanOrigin::Project => {
            (project_physical_location(loc, ctx), None)
        }
        // External Typst package file is not part of the user's repository; anchor the SARIF
        // location on the checked input file and include the exact package span in the message.
        Some(loc) => (
            fallback_physical_location(ctx),
            Some(format!("{}:{}:{}", loc.file, loc.line, loc.column)),
        ),
        // Detached spans fall back to the input document URI without a region so GitHub Code
        // Scanning never rejects the SARIF upload.
        None => (fallback_physical_location(ctx), None),
    };

    let mut msg_text = format!("{} (page {})", diag.message, diag.page);
    if let Some(pkg) = pkg_origin_note {
        msg_text.push_str(&format!(" [in package {pkg}]"));
    }
    if let Some(h) = &diag.hint {
        msg_text.push_str(&format!(". Hint: {h}"));
    }

    let related_locations = diag
        .related_locations
        .iter()
        .enumerate()
        .map(|(i, loc)| {
            let (physical_location, text) = if loc.origin == SpanOrigin::Project {
                (
                    project_physical_location(loc, ctx),
                    RELATED_LOCATION_MESSAGE.to_string(),
                )
            } else {
                (
                    fallback_physical_location(ctx),
                    format!(
                        "{RELATED_LOCATION_MESSAGE} [in package {}:{}:{}]",
                        loc.file, loc.line, loc.column
                    ),
                )
            };
            SarifRelatedLocation {
                id: i + 1,
                physical_location,
                message: SarifMessage { text },
            }
        })
        .collect();

    SarifResult {
        rule_id: diag.rule.as_str(),
        level: severity_to_sarif_level(diag.severity),
        message: SarifMessage { text: msg_text },
        locations: vec![SarifLocation { physical_location }],
        related_locations,
    }
}

fn project_physical_location(loc: &SourceLocation, ctx: &UriContext<'_>) -> SarifPhysicalLocation {
    SarifPhysicalLocation {
        artifact_location: SarifArtifactLocation {
            uri: ctx.project_uri(&loc.file),
        },
        region: Some(SarifRegion {
            start_line: loc.line.max(1),
            start_column: loc.column.max(1),
        }),
    }
}

fn fallback_physical_location(ctx: &UriContext<'_>) -> SarifPhysicalLocation {
    SarifPhysicalLocation {
        artifact_location: SarifArtifactLocation {
            uri: ctx.fallback_uri.clone(),
        },
        region: None,
    }
}

/// Builds `toolExecutionNotifications` for compiler warnings, report notes and truncation.
fn build_notifications(report: &Report, ctx: &UriContext<'_>) -> Vec<SarifNotification> {
    let mut out = Vec::new();

    for cw in &report.compiler_warnings {
        out.push(compiler_warning_notification(cw, ctx));
    }

    let mut has_incomplete_note = false;
    for note in &report.notes {
        let id = classify_note(note);
        has_incomplete_note |= id == NOTIFICATION_INCOMPLETE_CHECK;
        out.push(SarifNotification {
            level: "warning",
            descriptor: SarifDescriptorReference { id },
            message: SarifMessage { text: note.clone() },
            locations: vec![SarifLocation {
                physical_location: fallback_physical_location(ctx),
            }],
        });
    }

    if report.truncated && !has_incomplete_note {
        out.push(SarifNotification {
            level: "warning",
            descriptor: SarifDescriptorReference {
                id: NOTIFICATION_INCOMPLETE_CHECK,
            },
            message: SarifMessage {
                text: "rule output was truncated by a safety cap; the check is incomplete"
                    .to_string(),
            },
            locations: vec![SarifLocation {
                physical_location: fallback_physical_location(ctx),
            }],
        });
    }

    out
}

fn compiler_warning_notification(cw: &CompilerWarning, ctx: &UriContext<'_>) -> SarifNotification {
    let (level, id) = match cw.kind {
        CompilerWarningKind::UnknownFontFamily => ("warning", NOTIFICATION_FONT_WARNING),
        CompilerWarningKind::Other => ("note", NOTIFICATION_COMPILER_WARNING),
    };

    let mut text = cw.message.clone();
    let physical_location = match &cw.location {
        Some(loc) if loc.origin == SpanOrigin::Project => SarifPhysicalLocation {
            artifact_location: SarifArtifactLocation {
                uri: ctx.project_uri(&loc.file),
            },
            region: Some(SarifRegion {
                start_line: loc.line.max(1),
                start_column: loc.column.max(1),
            }),
        },
        Some(loc) => {
            text.push_str(&format!(
                " [in package {}:{}:{}]",
                loc.file, loc.line, loc.column
            ));
            fallback_physical_location(ctx)
        }
        None => fallback_physical_location(ctx),
    };
    for hint in &cw.hints {
        text.push_str(&format!(". Hint: {hint}"));
    }

    SarifNotification {
        level,
        descriptor: SarifDescriptorReference { id },
        message: SarifMessage { text },
        locations: vec![SarifLocation { physical_location }],
    }
}

/// Font-related notes (empty font paths, missing default font, text loss) map to the font
/// descriptor; everything else (e.g. truncation) marks the check as incomplete.
fn classify_note(note: &str) -> &'static str {
    if note.to_ascii_lowercase().contains("font") {
        NOTIFICATION_FONT_WARNING
    } else {
        NOTIFICATION_INCOMPLETE_CHECK
    }
}

fn severity_to_sarif_level(sev: Severity) -> &'static str {
    match sev {
        Severity::Error => "error",
        Severity::Warn => "warning",
        Severity::Off => "note",
    }
}

/// Resolves the checked input path (as given on the command line) to a SARIF URI.
fn input_uri(input: &str, cwd: Option<&Path>) -> String {
    let p = Path::new(input);
    let abs = match cwd {
        Some(c) if !p.is_absolute() => c.join(p),
        _ => p.to_path_buf(),
    };
    // Align symlinked paths with the canonical working directory / project root when possible.
    let abs = abs.canonicalize().unwrap_or(abs);
    relative_or_file_uri(&abs, cwd)
}

/// Lexically normalized path split into prefix, root flag and plain segments.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NormPath {
    /// Normalized Windows prefix (`C:`, `\\server\share`), never verbatim (`\\?\`).
    prefix: Option<NormPrefix>,
    has_root: bool,
    /// Normal segments; may start with `..` only for relative paths.
    parts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum NormPrefix {
    /// Drive letter, uppercased.
    Disk(char),
    Unc {
        server: String,
        share: String,
    },
    Other(String),
}

impl NormPrefix {
    fn from_prefix(prefix: Prefix<'_>) -> Self {
        match prefix {
            Prefix::Disk(d) | Prefix::VerbatimDisk(d) => {
                NormPrefix::Disk((d as char).to_ascii_uppercase())
            }
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => NormPrefix::Unc {
                server: server.to_string_lossy().into_owned(),
                share: share.to_string_lossy().into_owned(),
            },
            Prefix::Verbatim(s) => NormPrefix::Other(s.to_string_lossy().into_owned()),
            Prefix::DeviceNS(s) => NormPrefix::Other(format!(r"\\.\{}", s.to_string_lossy())),
        }
    }

    fn to_path_string(&self) -> String {
        match self {
            NormPrefix::Disk(d) => format!("{d}:"),
            NormPrefix::Unc { server, share } => format!(r"\\{server}\{share}"),
            NormPrefix::Other(s) => s.clone(),
        }
    }
}

impl NormPath {
    fn new(p: &Path) -> Self {
        let mut prefix = None;
        let mut has_root = false;
        let mut parts: Vec<String> = Vec::new();
        for comp in p.components() {
            match comp {
                Component::Prefix(pc) => {
                    let np = NormPrefix::from_prefix(pc.kind());
                    // Verbatim prefixes (`\\?\C:\`) always imply a root directory.
                    if matches!(
                        pc.kind(),
                        Prefix::VerbatimDisk(_) | Prefix::VerbatimUNC(..) | Prefix::Verbatim(_)
                    ) {
                        has_root = true;
                    }
                    prefix = Some(np);
                }
                Component::RootDir => has_root = true,
                Component::CurDir => {}
                Component::ParentDir => match parts.last() {
                    Some(last) if last != ".." => {
                        parts.pop();
                    }
                    // `..` above the root stays at the root.
                    _ if has_root => {}
                    _ => parts.push("..".to_string()),
                },
                Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            }
        }
        Self {
            prefix,
            has_root,
            parts,
        }
    }

    fn is_absolute(&self) -> bool {
        self.has_root
    }

    fn to_path_buf(&self) -> PathBuf {
        let mut out = PathBuf::new();
        if let Some(prefix) = &self.prefix {
            out.push(prefix.to_path_string());
        }
        if self.has_root {
            out.push(Component::RootDir.as_os_str());
        }
        for part in &self.parts {
            out.push(part);
        }
        out
    }

    fn to_file_uri(&self) -> String {
        let segments = encode_segments(&self.parts);
        match &self.prefix {
            Some(NormPrefix::Disk(d)) => format!("file:///{d}:/{segments}"),
            Some(NormPrefix::Unc { server, share }) => format!(
                "file://{}/{}/{segments}",
                encode_uri_segment(server),
                encode_uri_segment(share)
            ),
            Some(NormPrefix::Other(s)) => {
                format!("file:///{}/{segments}", encode_uri_segment(s))
            }
            None => format!("file:///{segments}"),
        }
    }
}

/// Lexically normalizes a path via [`Path::components`]: drops `.`, resolves `..` against
/// preceding segments and strips the Windows verbatim prefix (`\\?\C:\` → `C:\`).
pub fn normalize_path(p: &Path) -> PathBuf {
    NormPath::new(p).to_path_buf()
}

/// Resolves a path to a SARIF `artifactLocation.uri`.
///
/// - Inside `cwd` → relative URI (`dir/file.typ`).
/// - Outside `cwd` but on the same root/drive → relative URI with leading `../` segments.
/// - Different Windows drive/share → `file:///` URI.
/// - Without `cwd` → normalized path (`file:///` URI if it carries a Windows prefix).
///
/// Every segment is percent-encoded per RFC 3986 ([`encode_uri_segment`]).
pub fn relative_or_file_uri(abs_path: &Path, cwd: Option<&Path>) -> String {
    let target = NormPath::new(abs_path);

    let Some(cwd) = cwd else {
        if target.prefix.is_some() {
            return target.to_file_uri();
        }
        let segments = encode_segments(&target.parts);
        return if target.has_root {
            format!("/{segments}")
        } else {
            segments
        };
    };
    let base = NormPath::new(cwd);

    if !target.is_absolute() && target.prefix.is_none() {
        // Already relative to the working directory.
        return non_empty(encode_segments(&target.parts));
    }

    if target.prefix == base.prefix && target.has_root == base.has_root {
        let common = target
            .parts
            .iter()
            .zip(&base.parts)
            .take_while(|(a, b)| a == b)
            .count();
        let mut rel: Vec<String> = Vec::new();
        rel.extend(std::iter::repeat_n(
            "..".to_string(),
            base.parts.len() - common,
        ));
        rel.extend(target.parts[common..].iter().cloned());
        return non_empty(encode_segments(&rel));
    }

    target.to_file_uri()
}

fn non_empty(s: String) -> String {
    if s.is_empty() { ".".to_string() } else { s }
}

fn encode_segments(parts: &[String]) -> String {
    parts
        .iter()
        .map(|s| encode_uri_segment(s))
        .collect::<Vec<_>>()
        .join("/")
}

/// Percent-encodes one URI path segment per RFC 3986: only unreserved characters
/// (`A-Z a-z 0-9 - . _ ~`) stay literal, every other UTF-8 byte becomes uppercase `%XX`.
pub fn encode_uri_segment(seg: &str) -> String {
    let mut out = String::with_capacity(seg.len());
    for &b in seg.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CompilerWarningLocation, RuleId, SourceIndex};

    fn loc(file: &str, line: usize, column: usize, origin: SpanOrigin) -> SourceLocation {
        SourceLocation {
            file: file.to_string(),
            file_id_key: 1,
            line,
            column,
            byte_range: 0..1,
            origin,
        }
    }

    fn diag(location: Option<SourceLocation>) -> Diagnostic {
        Diagnostic {
            rule: RuleId::LayoutTextOverlap,
            severity: Severity::Error,
            page: 1,
            message: "text overlaps".to_string(),
            location,
            related_locations: Vec::new(),
            notes: Vec::new(),
            hint: None,
            metrics: serde_json::Value::Null,
        }
    }

    fn report(input: &str, root: &str, diagnostics: Vec<Diagnostic>) -> Report {
        Report {
            input: input.to_string(),
            root_dir: PathBuf::from(root),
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
            duration_ms: 1.0,
            compiler_warnings: Vec::new(),
            diagnostics,
            source_index: SourceIndex::default(),
        }
    }

    fn sarif_json(reports: &[Report], cwd: &str) -> serde_json::Value {
        let mut buf = Vec::new();
        write_sarif_with_cwd(reports, Some(Path::new(cwd)), &mut buf).unwrap();
        serde_json::from_slice(&buf).unwrap()
    }

    #[test]
    fn column_kind_is_unicode_code_points() {
        let v = sarif_json(&[report("/repo/main.typ", "/repo", Vec::new())], "/repo");
        assert_eq!(v["runs"][0]["columnKind"], "unicodeCodePoints");
        assert_eq!(v["version"], "2.1.0");
    }

    #[test]
    fn encode_uri_segment_rfc3986() {
        assert_eq!(
            encode_uri_segment("user#100% draft.typ"),
            "user%23100%25%20draft.typ"
        );
        assert_eq!(encode_uri_segment("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(encode_uri_segment("?[]"), "%3F%5B%5D");
        assert_eq!(encode_uri_segment("ä"), "%C3%A4");
        assert_eq!(encode_uri_segment("a/b"), "a%2Fb");
        // Slashes between segments are preserved.
        assert_eq!(
            relative_or_file_uri(
                Path::new("/repo/my docs/user#100% draft.typ"),
                Some(Path::new("/repo"))
            ),
            "my%20docs/user%23100%25%20draft.typ"
        );
    }

    #[test]
    fn normalize_path_handles_dot_segments() {
        assert_eq!(
            normalize_path(Path::new("/repo/./a/../b/c.typ")),
            PathBuf::from("/repo/b/c.typ")
        );
        assert_eq!(normalize_path(Path::new("/../x")), PathBuf::from("/x"));
        assert_eq!(
            normalize_path(Path::new("../a/./../b")),
            PathBuf::from("../b")
        );
    }

    #[cfg(windows)]
    #[test]
    fn normalize_path_strips_verbatim_prefix() {
        assert_eq!(
            normalize_path(Path::new(r"\\?\C:\repo\main.typ")),
            PathBuf::from(r"C:\repo\main.typ")
        );
        assert_eq!(
            relative_or_file_uri(
                Path::new(r"\\?\C:\repo\docs\main.typ"),
                Some(Path::new(r"C:\repo"))
            ),
            "docs/main.typ"
        );
        assert_eq!(
            relative_or_file_uri(Path::new(r"D:\other\a b.typ"), Some(Path::new(r"C:\repo"))),
            "file:///D:/other/a%20b.typ"
        );
    }

    #[test]
    fn path_resolution_inside_above_and_outside_cwd() {
        // Inside cwd.
        assert_eq!(
            relative_or_file_uri(
                Path::new("/repo/docs/chapter/main.typ"),
                Some(Path::new("/repo"))
            ),
            "docs/chapter/main.typ"
        );
        // Above cwd (`--root` is a parent of the working directory).
        assert_eq!(
            relative_or_file_uri(Path::new("/repo/main.typ"), Some(Path::new("/repo/sub"))),
            "../main.typ"
        );
        // Outside cwd: directory components are preserved.
        assert_eq!(
            relative_or_file_uri(
                Path::new("/work/other/doc.typ"),
                Some(Path::new("/work/repo"))
            ),
            "../other/doc.typ"
        );
        // Without cwd: normalized, percent-encoded path.
        assert_eq!(
            relative_or_file_uri(Path::new("/a/./b c.typ"), None),
            "/a/b%20c.typ"
        );
    }

    #[test]
    fn project_locations_resolve_against_root_dir() {
        let r = report(
            "/work/other/doc.typ",
            "/work/other",
            vec![diag(Some(loc("sub/doc.typ", 3, 5, SpanOrigin::Project)))],
        );
        let v = sarif_json(&[r], "/work/repo");
        let phys = &v["runs"][0]["results"][0]["locations"][0]["physicalLocation"];
        assert_eq!(phys["artifactLocation"]["uri"], "../other/sub/doc.typ");
        assert_eq!(phys["region"]["startLine"], 3);
        assert_eq!(phys["region"]["startColumn"], 5);
    }

    #[test]
    fn fallback_uri_is_resolved_and_encoded() {
        let pkg = loc("@preview/pkg:0.1.0/lib.typ", 2, 1, SpanOrigin::Package);
        let r = report(
            "drafts/user#100% draft.typ",
            "/nonexistent-typst-lens-test/repo",
            vec![diag(Some(pkg)), diag(None)],
        );
        let v = sarif_json(&[r], "/nonexistent-typst-lens-test/repo");
        let results = v["runs"][0]["results"].as_array().unwrap();
        for res in results {
            let phys = &res["locations"][0]["physicalLocation"];
            assert_eq!(
                phys["artifactLocation"]["uri"],
                "drafts/user%23100%25%20draft.typ"
            );
            assert!(phys.get("region").is_none());
        }
        assert!(
            results[0]["message"]["text"]
                .as_str()
                .unwrap()
                .contains("[in package @preview/pkg:0.1.0/lib.typ:2:1]")
        );

        // Absolute input outside cwd keeps its directory components.
        let r = report(
            "/nonexistent-typst-lens-test/other/a b.typ",
            "/nonexistent-typst-lens-test/other",
            vec![diag(None)],
        );
        let v = sarif_json(&[r], "/nonexistent-typst-lens-test/repo");
        assert_eq!(
            v["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
            "../other/a%20b.typ"
        );
    }

    #[test]
    fn partial_fingerprints_are_absent() {
        let r = report(
            "/repo/main.typ",
            "/repo",
            vec![diag(Some(loc("main.typ", 1, 1, SpanOrigin::Project)))],
        );
        let mut buf = Vec::new();
        write_sarif_with_cwd(&[r], Some(Path::new("/repo")), &mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        assert!(!text.contains("partialFingerprints"));
        assert!(!text.contains("primaryLocationLineHash"));
    }

    #[test]
    fn related_locations_are_populated() {
        let mut d = diag(Some(loc("main.typ", 4, 2, SpanOrigin::Project)));
        d.related_locations = vec![
            loc("main.typ", 2, 7, SpanOrigin::Project),
            loc("@preview/pkg:0.1.0/lib.typ", 9, 1, SpanOrigin::Package),
        ];
        let plain = diag(Some(loc("main.typ", 8, 1, SpanOrigin::Project)));
        let r = report("/repo/main.typ", "/repo", vec![d, plain]);
        let v = sarif_json(&[r], "/repo");
        let results = v["runs"][0]["results"].as_array().unwrap();
        let rel = results[0]["relatedLocations"].as_array().unwrap();
        assert_eq!(rel.len(), 2);
        assert_eq!(rel[0]["id"], 1);
        assert_eq!(
            rel[0]["physicalLocation"]["artifactLocation"]["uri"],
            "main.typ"
        );
        assert_eq!(rel[0]["physicalLocation"]["region"]["startLine"], 2);
        assert_eq!(rel[0]["physicalLocation"]["region"]["startColumn"], 7);
        assert_eq!(
            rel[0]["message"]["text"],
            "related overlapping text location"
        );
        assert_eq!(rel[1]["id"], 2);
        assert_eq!(
            rel[1]["physicalLocation"]["artifactLocation"]["uri"],
            "main.typ"
        );
        assert!(rel[1]["physicalLocation"].get("region").is_none());
        assert!(results[1].get("relatedLocations").is_none());
    }

    #[test]
    fn invocations_report_success_and_notifications() {
        let mut r = report("/repo/main.typ", "/repo", Vec::new());
        r.compiler_warnings = vec![
            CompilerWarning {
                message: "unknown font family: nonexistentf0nt".to_string(),
                kind: CompilerWarningKind::UnknownFontFamily,
                font_family: Some("nonexistentf0nt".to_string()),
                location: Some(CompilerWarningLocation {
                    file: "main.typ".to_string(),
                    line: 1,
                    column: 7,
                    origin: SpanOrigin::Project,
                }),
                hints: vec!["check the font name".to_string()],
            },
            CompilerWarning {
                message: "deprecated function".to_string(),
                kind: CompilerWarningKind::Other,
                font_family: None,
                location: None,
                hints: Vec::new(),
            },
        ];
        r.font_warnings = 1;
        r.truncated = true;
        r.notes = vec![
            "layout/text-overlap: page 1 output truncated after 50 findings".to_string(),
            "font path `fonts` contains no loadable fonts".to_string(),
        ];

        let v = sarif_json(&[r.clone()], "/repo");
        let inv = &v["runs"][0]["invocations"];
        assert_eq!(inv.as_array().unwrap().len(), 1);
        assert_eq!(inv[0]["executionSuccessful"], true);
        let n = inv[0]["toolExecutionNotifications"].as_array().unwrap();
        assert_eq!(n.len(), 4);
        assert_eq!(n[0]["level"], "warning");
        assert_eq!(n[0]["descriptor"]["id"], "typst-lens/font-warning");
        assert_eq!(
            n[0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
            "main.typ"
        );
        assert_eq!(
            n[0]["locations"][0]["physicalLocation"]["region"]["startColumn"],
            7
        );
        assert!(
            n[0]["message"]["text"]
                .as_str()
                .unwrap()
                .contains("Hint: check the font name")
        );
        assert_eq!(n[1]["level"], "note");
        assert_eq!(n[1]["descriptor"]["id"], "typst-lens/compiler-warning");
        assert_eq!(n[2]["level"], "warning");
        assert_eq!(n[2]["descriptor"]["id"], "typst-lens/incomplete-check");
        assert_eq!(n[3]["descriptor"]["id"], "typst-lens/font-warning");

        // Truncation without an explanatory note still yields an incomplete-check notification;
        // a failed report keeps `executionSuccessful: true` (SARIF §3.20.14) and reports `exitCode: 1`.
        r.compiler_warnings.clear();
        r.notes.clear();
        r.ok = false;
        let v = sarif_json(&[r], "/repo");
        let inv = &v["runs"][0]["invocations"][0];
        assert_eq!(inv["executionSuccessful"], true);
        assert_eq!(inv["exitCode"], 1);
        let n = inv["toolExecutionNotifications"].as_array().unwrap();
        assert_eq!(n.len(), 1);
        assert_eq!(n[0]["descriptor"]["id"], "typst-lens/incomplete-check");
    }

    #[test]
    fn clean_run_omits_notifications() {
        let v = sarif_json(&[report("/repo/main.typ", "/repo", Vec::new())], "/repo");
        let inv = &v["runs"][0]["invocations"][0];
        assert_eq!(inv["executionSuccessful"], true);
        assert_eq!(inv["exitCode"], 0);
        assert!(inv.get("toolExecutionNotifications").is_none());
    }
}
