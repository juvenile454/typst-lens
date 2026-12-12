use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use typst::diag::{FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Dict, Duration, IntoValue};
use typst::syntax::{
    DiagSpan, DiagSpanKind, FileId, RootedPath, Source, Span, VirtualPath, VirtualRoot,
};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Feature, Features, Library, LibraryExt, World};
use typst_kit::datetime::Time;
use typst_kit::diagnostics::{DiagnosticFormat, DiagnosticWorld, termcolor::WriteColor};
use typst_kit::downloader::{Downloader, SystemDownloader};
use typst_kit::files::{FileLoader, FileStore, FsRoot};
use typst_kit::fonts::{self, FontStore};
use typst_kit::packages::{FsPackages, SystemPackages, UniversePackages};

use crate::cli::TypstFeature;
use crate::model::{
    CompilerWarning, CompilerWarningKind, CompilerWarningLocation, SourceIndex, SourceLocation,
    SpanOrigin, stable_file_key,
};

/// Network downloader wrapper that supports `--offline` while still serving
/// already-cached `@preview` and `@local` packages.
enum LensDownloader {
    Offline,
    Online(SystemDownloader),
}

impl Downloader for LensDownloader {
    fn stream(&self, key: &dyn Any, url: &str) -> io::Result<(Option<usize>, Box<dyn Read>)> {
        match self {
            Self::Offline => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("network disabled (--offline): cannot download {url}"),
            )),
            Self::Online(inner) => inner.stream(key, url),
        }
    }
}

/// Configuration for building a shared [`FontStore`].
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FontConfig {
    pub font_paths: Vec<PathBuf>,
    pub ignore_system_fonts: bool,
    pub ignore_embedded_fonts: bool,
}

/// Result of a validated font store build; see [`try_build_font_store`].
pub struct FontLoadResult {
    pub store: FontStore,
    /// `true` if Typst's default text font (`Libertinus Serif`) is available.
    pub default_font_available: bool,
    /// Existing `--font-path` directories that contributed no fonts.
    pub empty_font_paths: Vec<PathBuf>,
}

/// Builds a [`FontStore`] and validates the font configuration.
///
/// Fails if a `--font-path` does not exist or is not a directory, or if no font
/// is available at all after applying the system/embedded font switches.
pub fn try_build_font_store(cfg: &FontConfig) -> Result<FontLoadResult, String> {
    for path in &cfg.font_paths {
        if !path.exists() {
            return Err(format!("font path `{}` does not exist", path.display()));
        }
        if !path.is_dir() {
            return Err(format!("font path `{}` is not a directory", path.display()));
        }
    }

    let mut store = FontStore::new();
    let mut empty_font_paths = Vec::new();
    for path in &cfg.font_paths {
        let entries: Vec<_> = fonts::scan(path).collect();
        if entries.is_empty() {
            empty_font_paths.push(path.clone());
        } else {
            store.extend(entries);
        }
    }
    if !cfg.ignore_system_fonts {
        store.extend(fonts::system());
    }
    #[cfg(feature = "embedded-fonts")]
    if !cfg.ignore_embedded_fonts {
        store.extend(fonts::embedded());
    }

    if store.book().families().next().is_none() {
        return Err(
            "no fonts available (check --font-path, --ignore-system-fonts, and \
             --ignore-embedded-fonts)"
                .to_string(),
        );
    }

    // `FontBook` keys families lowercased; `select_family` is an exact lookup.
    let default_font_available = store
        .book()
        .select_family("libertinus serif")
        .next()
        .is_some();
    Ok(FontLoadResult {
        store,
        default_font_available,
        empty_font_paths,
    })
}

/// Builds a [`FontStore`] according to CLI and config flags without validation.
/// Call once per process and share via [`Arc`] across multi-file checks.
///
/// Compatibility helper; prefer [`try_build_font_store`].
pub fn build_font_store(cfg: &FontConfig) -> FontStore {
    let mut store = FontStore::new();
    for dir in &cfg.font_paths {
        store.extend(fonts::scan(dir));
    }
    if !cfg.ignore_system_fonts {
        store.extend(fonts::system());
    }
    #[cfg(feature = "embedded-fonts")]
    if !cfg.ignore_embedded_fonts {
        store.extend(fonts::embedded());
    }
    store
}

/// Options for creating a [`LensWorld`] for a single document.
#[derive(Debug, Clone)]
pub struct WorldOptions {
    pub root: Option<PathBuf>,
    pub package_path: Option<PathBuf>,
    pub package_cache_path: Option<PathBuf>,
    pub offline: bool,
    pub sys_inputs: Vec<(String, String)>,
    pub creation_timestamp: Option<i64>,
    pub features: Vec<TypstFeature>,
}

struct LensFiles {
    main: FileId,
    project: FsRoot,
    packages: SystemPackages,
}

impl LensFiles {
    fn new(main_path: &Path, opts: &WorldOptions) -> Result<(Self, PathBuf), String> {
        let canonical = main_path
            .canonicalize()
            .map_err(|e| format!("failed to open input file `{}`: {e}", main_path.display()))?;
        if !canonical.is_file() {
            return Err(format!(
                "input path `{}` is not a file",
                main_path.display()
            ));
        }

        let root = match &opts.root {
            Some(r) => r
                .canonicalize()
                .map_err(|e| format!("invalid --root directory `{}`: {e}", r.display()))?,
            None => canonical
                .parent()
                .ok_or_else(|| {
                    format!(
                        "input file `{}` has no parent directory",
                        canonical.display()
                    )
                })?
                .to_path_buf(),
        };

        let vpath = VirtualPath::virtualize(&root, &canonical).map_err(|_| {
            format!(
                "input file `{}` is outside project root `{}`",
                canonical.display(),
                root.display()
            )
        })?;
        let main = RootedPath::new(VirtualRoot::Project, vpath).intern();

        let downloader = if opts.offline {
            LensDownloader::Offline
        } else {
            LensDownloader::Online(SystemDownloader::new(concat!(
                "typst-lens/",
                env!("CARGO_PKG_VERSION")
            )))
        };

        let data_pkgs = opts
            .package_path
            .as_ref()
            .map(|p| FsPackages::new(p.clone()))
            .or_else(FsPackages::system_data);
        let cache_pkgs = opts
            .package_cache_path
            .as_ref()
            .map(|p| FsPackages::new(p.clone()))
            .or_else(FsPackages::system_cache);
        let packages =
            SystemPackages::from_parts(data_pkgs, cache_pkgs, UniversePackages::new(downloader));

        Ok((
            Self {
                main,
                project: FsRoot::new(root.clone()),
                packages,
            },
            root,
        ))
    }

    fn root_for(&self, id: FileId) -> FileResult<FsRoot> {
        Ok(match id.root() {
            VirtualRoot::Project => self.project.clone(),
            VirtualRoot::Package(spec) => self.packages.obtain(spec)?,
        })
    }
}

impl FileLoader for LensFiles {
    fn load(&self, id: FileId) -> FileResult<Bytes> {
        self.root_for(id)?.load(id.vpath())
    }
}

/// Typst `World` implementation backed by `typst-kit 0.15.1`.
pub struct LensWorld {
    library: LazyHash<Library>,
    fonts: Arc<FontStore>,
    files: FileStore<LensFiles>,
    root_dir: PathBuf,
    now: Time,
    /// Every `FileId` Typst asked this world for, keyed by [`LensWorld::file_id_key`].
    seen_ids: Mutex<HashMap<u64, FileId>>,
}

impl LensWorld {
    pub fn new(
        main_path: &Path,
        opts: &WorldOptions,
        fonts: Arc<FontStore>,
    ) -> Result<Self, String> {
        let (loader, root_dir) = LensFiles::new(main_path, opts)?;

        let dict: Dict = opts
            .sys_inputs
            .iter()
            .map(|(k, v)| (k.as_str().into(), v.as_str().into_value()))
            .collect();

        let features: Features = opts
            .features
            .iter()
            .map(|f| match f {
                TypstFeature::Html => Feature::Html,
                TypstFeature::Bundle => Feature::Bundle,
                TypstFeature::A11yExtras => Feature::A11yExtras,
            })
            .collect();

        let library = Library::builder()
            .with_inputs(dict)
            .with_features(features)
            .build();

        let now = match opts.creation_timestamp {
            Some(ts) => Time::fixed_timestamp(ts)
                .map_err(|e| format!("invalid --creation-timestamp `{ts}`: {e}"))?,
            None => Time::system(),
        };

        let world = Self {
            library: LazyHash::new(library),
            fonts,
            files: FileStore::new(loader),
            root_dir,
            now,
            seen_ids: Mutex::new(HashMap::new()),
        };
        world.note_id(world.main());
        Ok(world)
    }

    fn note_id(&self, id: FileId) {
        let key = self.file_id_key(id);
        if let Ok(mut seen) = self.seen_ids.lock() {
            seen.insert(key, id);
        }
    }

    /// Resolves a [`SourceLocation::file_id_key`] to the on-disk path of a
    /// project file (canonicalized when possible).
    ///
    /// Returns `None` for unknown keys and for files from `@preview`/`@local`
    /// packages, which are not project files.
    pub fn project_file_path(&self, file_id_key: u64) -> Option<PathBuf> {
        let id = *self.seen_ids.lock().ok()?.get(&file_id_key)?;
        if matches!(id.root(), VirtualRoot::Package(_)) {
            return None;
        }
        let resolved = id.vpath().realize(&self.root_dir).ok()?;
        Some(resolved.canonicalize().unwrap_or(resolved))
    }

    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// Formats a `FileId` consistently using forward slashes.
    pub fn format_file_id(&self, id: FileId) -> String {
        match id.root() {
            VirtualRoot::Project => id.vpath().get_without_slash().to_string(),
            VirtualRoot::Package(spec) => format!("{spec}{}", id.vpath().get_with_slash()),
        }
    }

    /// Computes a stable `u64` key for a `FileId` to index [`SourceIndex`].
    pub fn file_id_key(&self, id: FileId) -> u64 {
        let prefix = match id.root() {
            VirtualRoot::Project => "project:",
            VirtualRoot::Package(_) => "package:",
        };
        let formatted = format!("{prefix}{}", self.format_file_id(id));
        stable_file_key(&formatted)
    }

    /// Resolves a Typst [`Span`] into a Typst-independent [`SourceLocation`].
    pub fn resolve_span(&self, span: Span) -> Option<SourceLocation> {
        self.resolve_diag_span(span)
    }

    /// Resolves a Typst [`DiagSpan`] (or [`Span`]) into a Typst-independent [`SourceLocation`].
    pub fn resolve_diag_span(&self, span: impl Into<DiagSpan>) -> Option<SourceLocation> {
        let (id, range) = match span.into().get() {
            DiagSpanKind::Detached => return None,
            DiagSpanKind::Number { id, num, sub_range } => {
                let src = self.source(id).ok()?;
                let range = src.range(num, sub_range)?;
                (id, range)
            }
            DiagSpanKind::Range { id, range } => (id, range),
        };
        let src = self.source(id).ok()?;
        let lines = src.lines();
        let line_idx = lines.byte_to_line(range.start)?;
        let col_idx = lines.byte_to_column(range.start)?;
        let origin = match id.root() {
            VirtualRoot::Project => SpanOrigin::Project,
            VirtualRoot::Package(_) => SpanOrigin::Package,
        };
        Some(SourceLocation {
            file: self.format_file_id(id),
            file_id_key: self.file_id_key(id),
            line: line_idx + 1,
            column: col_idx + 1,
            byte_range: range,
            origin,
        })
    }

    /// Returns all loaded Typst `Source` files (main file + all imported/included dependencies).
    ///
    /// Only the main file and dependencies with a `.typ` extension (case-insensitive) are
    /// parsed as Typst; data files read via `csv(..)`, `json(..)`, `read(..)`, images etc.
    /// are skipped so their contents never count as Typst markup.
    pub fn loaded_sources(&mut self) -> Vec<(FileId, Source)> {
        let mut ids: Vec<FileId> = Vec::new();
        let mut seen: HashSet<FileId> = HashSet::new();

        let main_id = self.main();
        seen.insert(main_id);
        ids.push(main_id);

        {
            let (_, deps) = self.files.dependencies();
            for id in deps {
                if seen.insert(id) && is_typst_source_path(id) {
                    ids.push(id);
                }
            }
        }

        let mut out = Vec::new();
        for id in ids {
            if let Ok(src) = self.source(id) {
                out.push((id, src));
            }
        }
        out
    }

    /// Snapshots all loaded Typst source files into a Typst-free [`SourceIndex`].
    pub fn build_source_index(&mut self) -> SourceIndex {
        let mut index = SourceIndex::default();
        for (id, src) in self.loaded_sources() {
            let key = self.file_id_key(id);
            let name = self.format_file_id(id);
            index.insert(key, name, src.text().to_string());
        }
        index
    }

    /// Converts Typst compiler warnings into Typst-free [`CompilerWarning`] structs.
    pub fn convert_compiler_warnings(&self, warnings: &[SourceDiagnostic]) -> Vec<CompilerWarning> {
        warnings
            .iter()
            .map(|w| {
                let location = self
                    .resolve_diag_span(w.span)
                    .map(|loc| CompilerWarningLocation {
                        file: loc.file,
                        line: loc.line,
                        column: loc.column,
                        origin: loc.origin,
                    });
                let hints = w.hints.iter().map(|h| h.v.to_string()).collect();
                let message = w.message.to_string();
                let (kind, font_family) = classify_warning(&message);
                CompilerWarning {
                    message,
                    kind,
                    font_family,
                    location,
                    hints,
                }
            })
            .collect()
    }

    /// Emits Typst compiler diagnostics using `typst-kit`'s `codespan-reporting` renderer.
    pub fn emit_compiler_diagnostics(
        &self,
        dest: &mut dyn WriteColor,
        diagnostics: &[SourceDiagnostic],
        short: bool,
    ) -> Result<(), String> {
        let fmt = if short {
            DiagnosticFormat::Short
        } else {
            DiagnosticFormat::Human
        };
        typst_kit::diagnostics::emit(dest, self, diagnostics.iter(), fmt)
            .map_err(|e| format!("failed to format compiler diagnostics: {e}"))
    }
}

/// Whether a file id names a Typst source file (`.typ` extension, case-insensitive).
fn is_typst_source_path(id: FileId) -> bool {
    id.vpath()
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("typ"))
}

/// Classifies a Typst warning message (`unknown font family: <FAMILY>`).
fn classify_warning(message: &str) -> (CompilerWarningKind, Option<String>) {
    match message.strip_prefix("unknown font family:") {
        Some(rest) => {
            let family = rest.trim();
            (
                CompilerWarningKind::UnknownFontFamily,
                (!family.is_empty()).then(|| family.to_string()),
            )
        }
        None => (CompilerWarningKind::Other, None),
    }
}

impl World for LensWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.files.loader().main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        self.note_id(id);
        self.files.source(id)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.note_id(id);
        self.files.file(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.now.today(offset)
    }
}

impl fmt::Debug for LensWorld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LensWorld")
            .field("root_dir", &self.root_dir)
            .field("main", &self.format_file_id(self.main()))
            .finish()
    }
}

impl DiagnosticWorld for LensWorld {
    fn name(&self, id: FileId) -> String {
        self.format_file_id(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use typst::syntax::package::PackageSpec;

    fn cfg(font_paths: Vec<PathBuf>, system: bool, embedded: bool) -> FontConfig {
        FontConfig {
            font_paths,
            ignore_system_fonts: !system,
            ignore_embedded_fonts: !embedded,
        }
    }

    #[test]
    fn rejects_nonexistent_font_path() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope");
        let err = try_build_font_store(&cfg(vec![missing.clone()], false, true))
            .err()
            .expect("must fail");
        assert_eq!(
            err,
            format!("font path `{}` does not exist", missing.display())
        );
    }

    #[test]
    fn rejects_font_path_that_is_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("font.ttf");
        std::fs::write(&file, b"not a font").unwrap();
        let err = try_build_font_store(&cfg(vec![file.clone()], false, true))
            .err()
            .expect("must fail");
        assert_eq!(
            err,
            format!("font path `{}` is not a directory", file.display())
        );
    }

    #[test]
    fn fails_with_zero_fonts() {
        let err = try_build_font_store(&cfg(vec![], false, false))
            .err()
            .expect("must fail");
        assert!(err.starts_with("no fonts available"), "{err}");
        assert!(err.contains("--font-path"), "{err}");
    }

    #[test]
    fn empty_font_dir_is_recorded_but_not_fatal() {
        let dir = tempfile::tempdir().unwrap();
        let res = try_build_font_store(&cfg(vec![dir.path().to_path_buf()], false, true))
            .expect("embedded fonts keep the store non-empty");
        assert_eq!(res.empty_font_paths, vec![dir.path().to_path_buf()]);
    }

    #[test]
    fn empty_font_dir_alone_is_zero_fonts_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(try_build_font_store(&cfg(vec![dir.path().to_path_buf()], false, false)).is_err());
    }

    #[test]
    fn embedded_fonts_provide_default_font() {
        let res = try_build_font_store(&cfg(vec![], false, true)).unwrap();
        assert!(res.default_font_available);
        assert!(res.empty_font_paths.is_empty());
        // `FontBook` keys are lowercase; mixed case does not match.
        assert!(
            res.store
                .book()
                .select_family("Libertinus Serif")
                .next()
                .is_none()
        );
    }

    #[test]
    fn classifies_unknown_font_family() {
        let (kind, family) = classify_warning("unknown font family: Foo Bar");
        assert_eq!(kind, CompilerWarningKind::UnknownFontFamily);
        assert_eq!(family.as_deref(), Some("Foo Bar"));

        let (kind, family) = classify_warning("unknown font family:   ");
        assert_eq!(kind, CompilerWarningKind::UnknownFontFamily);
        assert_eq!(family, None);

        let (kind, family) = classify_warning("some other warning");
        assert_eq!(kind, CompilerWarningKind::Other);
        assert_eq!(family, None);
    }

    fn test_world(dir: &Path) -> LensWorld {
        let main = dir.join("main.typ");
        std::fs::write(&main, "hello").unwrap();
        let opts = WorldOptions {
            root: None,
            package_path: None,
            package_cache_path: None,
            offline: true,
            sys_inputs: vec![],
            creation_timestamp: Some(0),
            features: vec![],
        };
        LensWorld::new(&main, &opts, Arc::new(FontStore::new())).unwrap()
    }

    #[test]
    fn convert_compiler_warnings_sets_kind() {
        let dir = tempfile::tempdir().unwrap();
        let world = test_world(dir.path());
        let warnings = vec![
            SourceDiagnostic::warning(Span::detached(), "unknown font family: Foo Bar"),
            SourceDiagnostic::warning(Span::detached(), "something else"),
        ];
        let out = world.convert_compiler_warnings(&warnings);
        assert_eq!(out[0].kind, CompilerWarningKind::UnknownFontFamily);
        assert_eq!(out[0].font_family.as_deref(), Some("Foo Bar"));
        assert_eq!(out[1].kind, CompilerWarningKind::Other);
        assert_eq!(out[1].font_family, None);
    }

    #[test]
    fn project_file_path_resolves_project_files_only() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub/a.typ"), "x").unwrap();
        let world = test_world(dir.path());
        let root = dir.path().canonicalize().unwrap();

        let main_key = world.file_id_key(world.main());
        assert_eq!(
            world.project_file_path(main_key),
            Some(root.join("main.typ"))
        );

        let sub =
            RootedPath::new(VirtualRoot::Project, VirtualPath::new("sub/a.typ").unwrap()).intern();
        assert!(world.source(sub).is_ok());
        assert_eq!(
            world.project_file_path(world.file_id_key(sub)),
            Some(root.join("sub/a.typ"))
        );

        let spec: PackageSpec = "@preview/foo:0.1.0".parse().unwrap();
        let pkg = RootedPath::new(
            VirtualRoot::Package(spec),
            VirtualPath::new("lib.typ").unwrap(),
        )
        .intern();
        let _ = world.source(pkg); // offline: fails, but the id is recorded
        assert_eq!(world.project_file_path(world.file_id_key(pkg)), None);

        assert_eq!(world.project_file_path(0xdead_beef), None);
    }
}
