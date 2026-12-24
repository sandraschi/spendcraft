#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]

use chrono::{Local, NaiveDate};
use clap::{Parser, Subcommand};
use craft_biz::bus::Bus;
use serde_json::json;
use spendcraft_core::*;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "spendcraft",
    author,
    version,
    about = "Local-first expense & Austrian Reisekosten (§26 EStG) engine. CLI + MCP."
)]
struct Cli {
    #[arg(long)]
    db: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Status,
    Submit {
        id: String,
        employee_id: String,
        employee_name: String,
        category: String,
        amount_cents: i64,
        #[arg(long, default_value = "0")]
        tax_cents: i64,
        #[arg(long)]
        iban: Option<String>,
        #[arg(long)]
        notes: Option<String>,
    },
    Show {
        id: String,
    },
    List {
        #[arg(long)]
        status: Option<String>,
    },
    Approve {
        id: String,
    },
    Reject {
        id: String,
        #[arg(long)]
        reason: Option<String>,
    },
    CalcDiaeten {
        hours: f64,
        #[arg(long)]
        free_lunch: bool,
        #[arg(long)]
        free_dinner: bool,
    },
    CalcKm {
        km: f64,
        #[arg(long, default_value = "car")]
        vehicle: String,
    },
    /// HMRC approved mileage for tax year 2026 to 2027. Miles, in pence.
    CalcUk {
        miles: f64,
        #[arg(long, default_value = "car")]
        vehicle: String,
        #[arg(long, default_value_t = 0.0)]
        miles_already: f64,
        #[arg(long, default_value_t = 0)]
        passengers: i64,
    },
    /// IRS business mileage for a 2026 trip date. Miles, in cents.
    CalcUs {
        miles: f64,
        /// Trip date, YYYY-MM-DD. The rate changes on 1 July 2026.
        date: String,
    },
    ExportSepa {
        claim_ids: Vec<String>,
        #[arg(long, default_value = "Fleet Organization")]
        payer_name: String,
        #[arg(long, default_value = "AT021200000123456789")]
        payer_iban: String,
        #[arg(long, default_value = "BAWAGATW")]
        payer_bic: String,
    },
    Stats,
    InboxDrain,
    Tools,
    Mcp,
}

fn resolve_db(path: Option<PathBuf>) -> PathBuf {
    if let Some(p) = path {
        return p;
    }
    if let Ok(p) = std::env::var("SPENDCRAFT_DB") {
        return PathBuf::from(p);
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let dir = PathBuf::from(local).join("spendcraft");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("spendcraft.db");
    }
    PathBuf::from("spendcraft.db")
}

/// The craft-biz bus every craft shares: `CRAFT_BIZ_BUS`, else
/// `%LOCALAPPDATA%\craft-biz\bus` (craft-biz `Bus::default_root`), where
/// ShopCraft, BillCraft, StockCraft and TaskCraft read and write.
/// `CRAFT_BUS_DIR`, the variable used here before, still wins when set.
fn resolve_bus() -> Option<Bus> {
    if let Ok(dir) = std::env::var("CRAFT_BUS_DIR") {
        if !dir.trim().is_empty() {
            return Some(Bus::new(PathBuf::from(dir)));
        }
    }
    Some(Bus::new(Bus::default_root()))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let db_path = resolve_db(cli.db);
    let store = SpendStore::open(&db_path)?;
    let bus = resolve_bus();
    let service = SpendService::new(store, bus);

    let Some(cmd) = cli.command else {
        println!("SpendCraft - Local-first expense & Austrian Reisekosten engine. Use --help for subcommands.");
        return Ok(());
    };

    match cmd {
        Commands::Status => {
            let s = service.store().stats()?;
            println!("Claims: {}", s.total_claims);
            println!("Total Volume: €{:.2}", s.total_amount_cents as f64 / 100.0);
            println!("Approved: €{:.2}", s.approved_amount_cents as f64 / 100.0);
            println!(
                "Reimbursed: €{:.2}",
                s.reimbursed_amount_cents as f64 / 100.0
            );
            println!("Pending Approval: {}", s.pending_approval_count);
        }
        Commands::Submit {
            id,
            employee_id,
            employee_name,
            category,
            amount_cents,
            tax_cents,
            iban,
            notes,
        } => {
            let today = Local::now().date_naive();
            let c = service.store().submit_claim(
                &id,
                &employee_id,
                &employee_name,
                iban.as_deref(),
                &category,
                amount_cents,
                tax_cents,
                today,
                None,
                None,
                notes.as_deref(),
            )?;
            println!(
                "Submitted expense claim {} for {} (€{:.2})",
                c.id,
                c.employee_name,
                c.amount_cents as f64 / 100.0
            );
        }
        Commands::Show { id } => {
            let c = service.store().get_claim(&id)?;
            println!("Claim: {}", c.id);
            println!("Employee: {} ({})", c.employee_name, c.employee_id);
            println!("Category: {}", c.category);
            println!(
                "Amount: €{:.2} (Tax: €{:.2})",
                c.amount_cents as f64 / 100.0,
                c.tax_cents as f64 / 100.0
            );
            println!("Status: {:?}", c.status);
            println!("Date: {}", c.claim_date);
            if let Some(n) = c.notes {
                println!("Notes: {}", n);
            }
        }
        Commands::List { status } => {
            let filter = status.as_deref().and_then(ClaimStatus::from_str_opt);
            let claims = service.store().list_claims(filter)?;
            for c in claims {
                println!(
                    "{:14} {:16} {:16} {:10} €{:.2}",
                    c.id,
                    c.employee_name,
                    c.category,
                    c.status.as_str(),
                    c.amount_cents as f64 / 100.0
                );
            }
        }
        Commands::Approve { id } => {
            let c = service.approve_claim(&id)?;
            println!(
                "Approved claim {} (€{:.2})",
                c.id,
                c.amount_cents as f64 / 100.0
            );
        }
        Commands::Reject { id, reason } => {
            let c = service.reject_claim(&id, reason.as_deref())?;
            println!("Rejected claim {}", c.id);
        }
        Commands::CalcDiaeten {
            hours,
            free_lunch,
            free_dinner,
        } => {
            let cents = SpendStore::calculate_tagesdiaeten(hours, free_lunch, free_dinner);
            println!(
                "Austrian §26 EStG Tagesdiäten for {:.1}h (Lunch: {}, Dinner: {}): €{:.2}",
                hours,
                free_lunch,
                free_dinner,
                cents as f64 / 100.0
            );
        }
        Commands::CalcKm { km, vehicle } => {
            let cents = SpendStore::calculate_kilometergeld(km, &vehicle);
            println!(
                "Austrian §26 EStG Kilometergeld for {:.1}km ({}): €{:.2}",
                km,
                vehicle,
                cents as f64 / 100.0
            );
        }
        Commands::CalcUk {
            miles,
            vehicle,
            miles_already,
            passengers,
        } => {
            let result = SpendStore::calculate_uk_amap(miles, &vehicle, passengers, miles_already)?;
            println!(
                "HMRC uk-amap-2026 for {miles} miles ({vehicle}): £{:.2}",
                result.minor_units as f64 / 100.0
            );
        }
        Commands::CalcUs { miles, date } => {
            let on = NaiveDate::parse_from_str(&date, "%Y-%m-%d")?;
            let result = SpendStore::calculate_us_business_mileage(miles, on)?;
            println!(
                "IRS us-irs-mileage-2026 for {miles} miles on {date}: ${:.2}",
                result.minor_units as f64 / 100.0
            );
        }
        Commands::ExportSepa {
            claim_ids,
            payer_name,
            payer_iban,
            payer_bic,
        } => {
            let xml = service.store().export_sepa_reimbursement(
                &claim_ids,
                &payer_name,
                &payer_iban,
                &payer_bic,
            )?;
            println!("{xml}");
        }
        Commands::Stats => {
            let s = service.store().stats()?;
            println!("{}", serde_json::to_string_pretty(&s)?);
        }
        Commands::InboxDrain => {
            let res = service.drain_inbox()?;
            println!(
                "Drained {} travel events from inbox. Created: {:?}",
                res.processed, res.created_claims
            );
        }
        Commands::Tools => {
            print_tools_catalog();
        }
        Commands::Mcp => {
            run_mcp_server(service)?;
        }
    }

    Ok(())
}

fn print_tools_catalog() {
    println!(
        "{}",
        serde_json::to_string_pretty(&spendcraft_core::tools::tools()).unwrap_or_default()
    );
}

/// Newest MCP revision this server speaks.
const PROTOCOL_VERSION: &str = "2026-07-28";
/// Revisions this server can answer in. On `initialize` the client's requested version is
/// echoed when listed, else [`PROTOCOL_VERSION`] (MCP version negotiation, as in devcraft).
/// Claude Code rejected a fixed 2026-07-28 reply ("protocol version is not supported"), BUG-098.
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[
    PROTOCOL_VERSION,
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

fn negotiate_protocol(params: Option<&serde_json::Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(serde_json::Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

fn run_mcp_server(service: SpendService) -> Result<(), Box<dyn std::error::Error>> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let Ok(req) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };

        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let id = req.get("id").cloned();

        match method {
            "initialize" => {
                let resp = json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocolVersion": negotiate_protocol(req.get("params")),
                        "serverInfo": { "name": "spendcraft-mcp", "version": env!("CARGO_PKG_VERSION") },
                        "capabilities": { "tools": {} }
                    }
                });
                writeln!(stdout, "{}", serde_json::to_string(&resp)?)?;
                stdout.flush()?;
            }
            "tools/list" => {
                let resp = json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "tools": spendcraft_core::tools::tools()
                    }
                });
                writeln!(stdout, "{}", serde_json::to_string(&resp)?)?;
                stdout.flush()?;
            }
            "tools/call" => {
                let tool_name = req
                    .get("params")
                    .and_then(|p| p.get("name"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("");
                let args = req
                    .get("params")
                    .and_then(|p| p.get("arguments"))
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                // One table for the MCP server, the window and the chat.
                let (text, is_error) =
                    match spendcraft_core::tools::call(&service, tool_name, &args) {
                        Ok(v) => (serde_json::to_string_pretty(&v)?, false),
                        Err(e) => (e, true),
                    };
                let resp = json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": text }],
                        "isError": is_error
                    }
                });
                writeln!(stdout, "{}", serde_json::to_string(&resp)?)?;
                stdout.flush()?;
            }
            _ => {
                if let Some(id) = id {
                    let resp = json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "Method not found" } });
                    writeln!(stdout, "{}", serde_json::to_string(&resp)?)?;
                    stdout.flush()?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod bug098_negotiate_tests {
    use super::*;

    #[test]
    fn initialize_echoes_a_supported_client_version() {
        let p = |v: &str| serde_json::json!({ "protocolVersion": v });
        assert_eq!(negotiate_protocol(Some(&p("2024-11-05"))), "2024-11-05");
        assert_eq!(negotiate_protocol(Some(&p("2025-06-18"))), "2025-06-18");
        assert_eq!(negotiate_protocol(Some(&p("1999-01-01"))), PROTOCOL_VERSION);
        assert_eq!(negotiate_protocol(None), PROTOCOL_VERSION);
    }
}
