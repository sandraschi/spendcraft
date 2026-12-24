#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]

use clap::Parser;
use eframe::egui;
use spendcraft_app::{resolve_db, run_smoke_checks, SpendApp};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "spendcraft-app",
    about = "Sovereign Austrian Expense & Reisekosten (§26 EStG) Desktop App"
)]
struct Args {
    #[arg(long)]
    smoke: bool,
    #[arg(long)]
    db: Option<PathBuf>,
    #[arg(long)]
    dark: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw: Vec<String> = std::env::args().collect();
    if !raw.iter().any(|a| a == "--classic") {
        suite_window(raw);
        return Ok(());
    }
    let args = Args::parse_from(raw.iter().filter(|a| *a != "--classic"));
    if args.smoke {
        return run_smoke_checks();
    }

    let db_path = resolve_db(args.db);
    let app = SpendApp::open(db_path, args.dark)?;

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([960.0, 600.0])
            .with_title("SpendCraft - Sovereign Expense & Reisekosten (§26 EStG)"),
        ..Default::default()
    };

    eframe::run_native(
        "SpendCraft",
        native_options,
        Box::new(|cc| {
            craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| format!("Eframe runtime error: {e}").into())
}

/// The standard craft window (suite shell).
fn suite_window(raw: Vec<String>) {
    use craft_biz_ui::app::{self, Args as ShellArgs, Shell};
    use spendcraft_app::suite::{settings_file, SpendSuite};
    let args = match ShellArgs::parse_from(raw.into_iter().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(if e == app::HELP { 0 } else { 2 });
        }
    };
    let suite = match SpendSuite::open(resolve_db(args.db.clone())) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("spendcraft: {e}");
            std::process::exit(1);
        }
    };
    let settings = settings_file();
    if let Some(parent) = settings.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut sh = Shell::new(suite, Some(settings)).with_args(&args);
    if args.smoke {
        match sh.smoke() {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("smoke: {e}");
                std::process::exit(1);
            }
        }
    }
    if let Err(e) = sh.run(args.size.or(Some((1280.0, 800.0)))) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
