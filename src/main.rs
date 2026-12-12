use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser;
use typst_kit::fonts::FontStore;

use typst_lens::cli::{Cli, Command, OutputFormat};
use typst_lens::config::EffectiveConfig;
use typst_lens::output::{emit_reports, emit_rules};
use typst_lens::world::{FontConfig, WorldOptions, try_build_font_store};
use typst_lens::{check_file, init_config, print_run_error};

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Check(args) => run_check(&args),
        Command::Rules(args) => {
            let mut stdout = std::io::stdout().lock();
            if let Err(e) = emit_rules(args.format, &mut stdout) {
                eprintln!("error: {e}");
                return ExitCode::from(2);
            }
            ExitCode::SUCCESS
        }
        Command::Init(args) => {
            let cwd = match std::env::current_dir() {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("error: failed to determine current directory: {e}");
                    return ExitCode::from(2);
                }
            };
            match init_config(&cwd, args.force) {
                Ok(path) => {
                    println!("Created {}", path.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(2)
                }
            }
        }
    }
}

/// Shared font store plus the `--font-path` directories that contributed no fonts.
type CachedFonts = (Arc<FontStore>, Vec<PathBuf>);

fn run_check(args: &typst_lens::cli::CheckArgs) -> ExitCode {
    let short = args.format == OutputFormat::Short;
    let mut font_cache: HashMap<FontCacheKey, CachedFonts> = HashMap::new();
    let mut reports = Vec::with_capacity(args.inputs.len());

    for input in &args.inputs {
        let config = match EffectiveConfig::load_and_merge(input, args) {
            Ok(c) => c,
            Err(msg) => {
                eprintln!("error: {msg}");
                return ExitCode::from(2);
            }
        };

        let font_cfg = FontConfig {
            font_paths: config.font_paths.clone(),
            ignore_system_fonts: config.ignore_system_fonts,
            ignore_embedded_fonts: config.ignore_embedded_fonts,
        };
        let cache_key = FontCacheKey::from(&font_cfg);
        let (fonts, empty_font_paths) = match font_cache.get(&cache_key) {
            Some(cached) => cached.clone(),
            None => match try_build_font_store(&font_cfg) {
                Ok(loaded) => {
                    let entry: CachedFonts = (Arc::new(loaded.store), loaded.empty_font_paths);
                    font_cache.insert(cache_key, entry.clone());
                    entry
                }
                Err(msg) => {
                    // Exit 2 before anything is written to stdout (`-f json` / `-f sarif`).
                    eprintln!("error: {msg}");
                    return ExitCode::from(2);
                }
            },
        };

        let world_opts = WorldOptions {
            root: args.root.clone(),
            package_path: args.package_path.clone(),
            package_cache_path: args.package_cache_path.clone(),
            offline: config.offline,
            sys_inputs: args.sys_inputs.clone(),
            creation_timestamp: args.creation_timestamp,
            features: args.features.clone(),
        };

        match check_file(input, &world_opts, &config, fonts) {
            Ok(mut outcome) => {
                for w in &outcome.ignore_warnings {
                    eprintln!("warning: {}:{}: {}", w.file, w.line, w.message);
                }
                for p in &empty_font_paths {
                    outcome.report.notes.push(format!(
                        "font path `{}` contains no loadable fonts",
                        p.display()
                    ));
                }
                reports.push(outcome.report);
            }
            Err(err) => {
                print_run_error(&err, args.color, short);
                return ExitCode::from(2);
            }
        }
    }

    if let Err(e) = emit_reports(&reports, args.format, args.color) {
        eprintln!("error: {e}");
        return ExitCode::from(2);
    }

    if reports.iter().all(|r| r.ok) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct FontCacheKey {
    font_paths: Vec<PathBuf>,
    ignore_system_fonts: bool,
    ignore_embedded_fonts: bool,
}

impl From<&FontConfig> for FontCacheKey {
    fn from(cfg: &FontConfig) -> Self {
        Self {
            font_paths: cfg.font_paths.clone(),
            ignore_system_fonts: cfg.ignore_system_fonts,
            ignore_embedded_fonts: cfg.ignore_embedded_fonts,
        }
    }
}
