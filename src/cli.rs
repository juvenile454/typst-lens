use std::path::PathBuf;

use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

const ENV_PATH_SEP: char = if cfg!(windows) { ';' } else { ':' };

/// Deterministic layout preflight linter for Typst documents.
#[derive(Debug, Parser)]
#[command(
    name = "typst-lens",
    version,
    about = "Deterministic layout preflight linter for Typst documents",
    long_about = "Compiles Typst documents with Typst 0.15.1 and checks the laid-out frames for silent clipping, container/page overflow, text collisions, missing glyphs, and low contrast."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Compile and run layout preflight checks on one or more Typst files.
    Check(Box<CheckArgs>),

    /// List all available preflight rules and their defaults.
    Rules(RulesArgs),

    /// Write a starter `typst-lens.toml` configuration file in the current directory.
    Init(InitArgs),
}

#[derive(Debug, Args)]
pub struct CheckArgs {
    /// One or more Typst input files to check.
    #[arg(required = true, value_name = "INPUT")]
    pub inputs: Vec<PathBuf>,

    // ---- Preflight options ----
    /// Output format on stdout.
    #[arg(short = 'f', long = "format", value_enum, default_value_t = OutputFormat::Pretty)]
    pub format: OutputFormat,

    /// Explicit path to a `typst-lens.toml` configuration file.
    #[arg(
        short = 'c',
        long = "config",
        value_name = "PATH",
        conflicts_with = "no_config"
    )]
    pub config: Option<PathBuf>,

    /// Ignore any `typst-lens.toml` configuration files.
    #[arg(long = "no-config")]
    pub no_config: bool,

    /// Treat linter warnings, missing font warnings, and truncated checks as errors (exit code 1).
    #[arg(long = "strict")]
    pub strict: bool,

    /// Allow specific missing font family warnings without failing `--strict` (repeatable, case-insensitive).
    #[arg(long = "allow-missing-font", value_name = "FAMILY", action = ArgAction::Append)]
    pub allow_missing_fonts: Vec<String>,

    /// Disable network downloads for `@preview` packages (cached packages still work).
    #[arg(long = "offline")]
    pub offline: bool,

    /// Optional inner safety margin for `layout/page-overflow` (e.g. `10mm`, `20pt`, `0.5in`).
    #[arg(long = "margin", value_name = "LEN")]
    pub margin: Option<String>,

    /// Set a rule severity to `error` (repeatable).
    #[arg(long = "deny", value_name = "RULE", action = ArgAction::Append)]
    pub deny: Vec<String>,

    /// Set a rule severity to `warn` (repeatable).
    #[arg(long = "warn", value_name = "RULE", action = ArgAction::Append)]
    pub warn: Vec<String>,

    /// Disable a rule (`off`) (repeatable).
    #[arg(long = "allow", value_name = "RULE", action = ArgAction::Append)]
    pub allow: Vec<String>,

    /// Restrict checks to specific 1-based page numbers or ranges (e.g. `1-5,10`).
    #[arg(long = "pages", value_name = "SPEC")]
    pub pages: Option<String>,

    /// Control colored terminal output (respects `NO_COLOR` when set to `auto`).
    #[arg(long = "color", value_enum, default_value_t = ColorChoice::Auto)]
    pub color: ColorChoice,

    // ---- Typst compile parity options ----
    /// Project root directory for absolute paths in Typst.
    #[arg(long = "root", value_name = "DIR", env = "TYPST_ROOT")]
    pub root: Option<PathBuf>,

    /// Additional directories to search for fonts (repeatable).
    #[arg(
        long = "font-path",
        value_name = "DIR",
        env = "TYPST_FONT_PATHS",
        value_delimiter = ENV_PATH_SEP,
        action = ArgAction::Append
    )]
    pub font_paths: Vec<PathBuf>,

    /// Do not scan system fonts (faster and reproducible in CI).
    #[arg(long = "ignore-system-fonts")]
    pub ignore_system_fonts: bool,

    /// Do not load embedded Typst fonts (`typst-assets`).
    #[arg(long = "ignore-embedded-fonts")]
    pub ignore_embedded_fonts: bool,

    /// Pass string key-value pairs to `sys.inputs` (repeatable, `KEY=VALUE`).
    #[arg(
        long = "input",
        value_name = "KEY=VALUE",
        value_parser = parse_key_val,
        action = ArgAction::Append
    )]
    pub sys_inputs: Vec<(String, String)>,

    /// Custom directory for local packages.
    #[arg(long = "package-path", value_name = "DIR", env = "TYPST_PACKAGE_PATH")]
    pub package_path: Option<PathBuf>,

    /// Custom cache directory for downloaded `@preview` packages.
    #[arg(
        long = "package-cache-path",
        value_name = "DIR",
        env = "TYPST_PACKAGE_CACHE_PATH"
    )]
    pub package_cache_path: Option<PathBuf>,

    /// Fixed UNIX timestamp (seconds) for `datetime.today()`.
    #[arg(
        long = "creation-timestamp",
        value_name = "UNIX",
        env = "SOURCE_DATE_EPOCH"
    )]
    pub creation_timestamp: Option<i64>,

    /// Enable experimental Typst features (comma-separated or repeatable).
    #[arg(
        long = "features",
        value_enum,
        value_delimiter = ',',
        action = ArgAction::Append
    )]
    pub features: Vec<TypstFeature>,
}

#[derive(Debug, Args)]
pub struct RulesArgs {
    /// Output format for the rule listing.
    #[arg(short = 'f', long = "format", value_enum, default_value_t = RulesFormat::Pretty)]
    pub format: RulesFormat,
}

#[derive(Debug, Args)]
pub struct InitArgs {
    /// Overwrite an existing `typst-lens.toml` file.
    #[arg(long = "force")]
    pub force: bool,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, ValueEnum)]
pub enum OutputFormat {
    Pretty,
    Short,
    Json,
    Sarif,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, ValueEnum)]
pub enum RulesFormat {
    Pretty,
    Json,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, ValueEnum)]
pub enum ColorChoice {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, ValueEnum)]
pub enum TypstFeature {
    Html,
    Bundle,
    #[value(name = "a11y-extras")]
    A11yExtras,
}

fn parse_key_val(s: &str) -> Result<(String, String), String> {
    let Some((k, v)) = s.split_once('=') else {
        return Err(format!("invalid --input value `{s}`: expected `KEY=VALUE`"));
    };
    if k.is_empty() {
        return Err(format!("invalid --input value `{s}`: key cannot be empty"));
    }
    Ok((k.to_string(), v.to_string()))
}
