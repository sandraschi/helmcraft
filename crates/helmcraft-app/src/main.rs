#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! `helmcraft-app`: Standalone binary entrypoint.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_biz_ui::{app, shell};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = match app::Args::parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return if e == app::HELP {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            };
        }
    };
    let db = args.db.clone().unwrap_or_else(helmcraft_app::default_db);
    if let Some(parent) = db.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let settings_file = shell::settings_path(&db);
    if !settings_file.exists() {
        let prefs = shell::UiSettings {
            lang: "en".into(),
            ..shell::UiSettings::default()
        };
        let _ = prefs.save(&settings_file);
    }
    let application = match helmcraft_app::open(&db) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("cannot open {}: {e}", db.display());
            return ExitCode::FAILURE;
        }
    };
    let mut sh = app::Shell::new(application, Some(settings_file))
        .with_args(&args)
        .with_opener(db.clone(), helmcraft_app::open);
    if args.smoke {
        return match sh.smoke() {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("smoke: {e}");
                ExitCode::FAILURE
            }
        };
    }
    match sh.run(args.size) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
