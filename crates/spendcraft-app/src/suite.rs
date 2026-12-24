//! SpendCraft on the craft-biz-ui suite shell: the four tabs sit in the rail;
//! menus, zoom, skins, language, the Help Center, the command palette, the
//! signals dock and the shared chat dock come from the shell, like in every
//! other back-office craft.
//!
//! The tabs are drawn by [`SpendApp`], the same code SMBCraft embeds.
//! `spendcraft-app --classic` still opens the earlier bookend window.

use crate::{ActiveTab, SpendApp};
use craft_biz::bus::Bus;
use craft_biz_ui::app::{AppMenus, Frame, NavEntry, SuiteApp, Wiring};
use craft_biz_ui::help::{AppInfo, Doc};
use craft_biz_ui::Tone;
use eframe::egui::Ui;
use serde_json::{json, Value};
use spendcraft_core::tools;
use std::path::PathBuf;

/// Rail order; a tab's index is its place here.
pub const VIEWS: [ActiveTab; 4] = [
    ActiveTab::Claims,
    ActiveTab::Fahrtenbuch,
    ActiveTab::Reisekosten,
    ActiveTab::SepaBatches,
];

/// Where each tool is done in the window (craft_biz_ui::coverage).
pub const COVERAGE: &[(&str, &str)] = &[
    ("spend_stats", "status bar"),
    ("expense_submit", "Claims: New claim"),
    ("expense_approve", "Claims: Approve"),
    ("expense_reject", "Claims: Reject"),
    ("expense_get", "Claims: selected claim"),
    ("expense_list", "Claims: table and board"),
    ("calc_tagesdiaeten", "Travel allowances: per diem"),
    ("calc_kilometergeld", "Travel allowances: mileage"),
    ("calc_uk_amap", "Travel allowances: UK mileage"),
    ("calc_us_business_mileage", "Travel allowances: US mileage"),
    ("export_sepa_reimbursement", "SEPA batches: XML preview"),
    ("inbox_drain", "Signals dock: Drain"),
];

fn index_of(tab: ActiveTab) -> usize {
    VIEWS.iter().position(|v| *v == tab).unwrap_or(0)
}

pub struct SpendSuite {
    app: SpendApp,
    /// Shown when the service runs without a bus of its own.
    bus: Bus,
    last_view: usize,
}

impl SpendSuite {
    pub fn open(db: PathBuf) -> Result<SpendSuite, String> {
        let mut app = SpendApp::open(db, false)?;
        app.suite = true;
        let last_view = index_of(app.active_tab);
        Ok(SpendSuite {
            app,
            bus: Bus::new(Bus::default_root()),
            last_view,
        })
    }
}

/// Settings file of the window (zoom, theme, skin, language, layout).
pub fn settings_file() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("spendcraft").join("suite.json")
}

impl SuiteApp for SpendSuite {
    fn name(&self) -> &'static str {
        "SpendCraft"
    }

    fn id(&self) -> &'static str {
        "spendcraft"
    }

    fn tone(&self) -> Tone {
        Tone::Warn
    }

    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    fn tools(&self) -> Vec<Value> {
        tools::tools()
    }

    fn call(&mut self, tool: &str, args: &Value) -> Result<Value, String> {
        let out = tools::call(&self.app.service, tool, args);
        self.app.refresh();
        out
    }

    fn reload(&mut self) -> Result<(), String> {
        self.app.refresh();
        Ok(())
    }

    fn nav(&self, f: &Frame) -> Vec<NavEntry> {
        vec![
            NavEntry::new("B", f.t("Belege", "Claims"))
                .view(0)
                .group(f.t("Spesen", "Expenses"))
                .badge(self.app.stats.pending_approval_count, Tone::Warn),
            NavEntry::new("F", f.t("Fahrtenbuch", "Trip log")).view(1),
            NavEntry::new("R", f.t("Reisekosten", "Travel allowances")).view(2),
            NavEntry::new("S", f.t("SEPA-Stapel", "SEPA batches"))
                .view(3)
                .group(f.t("Auszahlung", "Payout")),
        ]
    }

    fn view(&mut self, ui: &mut Ui, view: usize, f: &mut Frame) {
        if view != self.last_view {
            self.app.active_tab = VIEWS.get(view).copied().unwrap_or(ActiveTab::Claims);
        }
        self.app.set_lang_de(f.lang_de);
        self.app.settings.dark = f.dark;
        self.app.render_body(ui, false);
        let now = index_of(self.app.active_tab);
        if now != view {
            f.goto(now);
        }
        self.last_view = now;
    }

    fn bus(&self) -> &Bus {
        self.app.service.bus().unwrap_or(&self.bus)
    }

    fn wiring(&self) -> Wiring {
        (
            vec![(
                "travel.logged",
                "TeamCraft: a logged trip that becomes a claim",
            )],
            vec![
                (
                    "expense.approved",
                    "BillCraft / BuchCraft: an approved claim to book",
                ),
                ("expense.rejected", "TeamCraft: a rejected claim"),
                (
                    "reimbursement.batched",
                    "BuchCraft and BillCraft: a SEPA batch was made",
                ),
            ],
        )
    }

    fn drain_tool(&self) -> Option<&'static str> {
        Some("inbox_drain")
    }

    fn status_info(&self) -> String {
        let s = &self.app.stats;
        format!(
            "claims {} | waiting {} | trips {} | batches {}",
            s.total_claims,
            s.pending_approval_count,
            s.total_trips,
            self.app.batches.len()
        )
    }

    fn smoke_tool(&self) -> &'static str {
        "spend_stats"
    }

    fn menus(&self, _f: &Frame) -> AppMenus {
        AppMenus::default()
    }

    fn save(&mut self) -> Result<String, String> {
        Ok("SpendCraft stores every change at once.".into())
    }

    fn close(&mut self) {
        self.app.active_tab = ActiveTab::Claims;
    }

    fn info(&self) -> AppInfo {
        AppInfo {
            name: self.name().into(),
            version: self.version().into(),
            license: "MIT OR Apache-2.0".into(),
            description:
                "Expense claims, trip log, travel allowances (AT, UK, US) and SEPA reimbursement batches."
                    .into(),
            repository: "https://github.com/sandraschi/spendcraft".into(),
            ..AppInfo::default()
        }
    }

    fn help_md(&self) -> Option<&'static str> {
        Some(include_str!("../../../HELP.md"))
    }

    fn docs(&self) -> Vec<Doc> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        vec![
            Doc::embedded(
                "README",
                root.join("README.md"),
                include_str!("../../../README.md"),
            ),
            Doc::embedded(
                "HELP",
                root.join("HELP.md"),
                include_str!("../../../HELP.md"),
            ),
            Doc::embedded(
                "PRD",
                root.join("docs/PRD.md"),
                include_str!("../../../docs/PRD.md"),
            ),
            Doc::embedded(
                "Changelog",
                root.join("CHANGELOG.md"),
                include_str!("../../../CHANGELOG.md"),
            ),
        ]
    }

    /// Shared chat dock (Window > Chat, Ctrl+J) over the expense tools.
    fn chat(&self) -> bool {
        true
    }

    fn chat_selection(&mut self, view: usize) -> Option<Value> {
        Some(json!({
            "tab": format!("{:?}", VIEWS.get(view).copied().unwrap_or(ActiveTab::Claims)),
            "selected_claim": self.app.selected_claim,
        }))
    }

    fn chat_confirm_note(&self, tool: &str, _args: &Value) -> Option<String> {
        match craft_biz::mcp::normalize_tool_name(tool).as_str() {
            "expense_approve" => Some("Approves the claim and sends it on for booking.".into()),
            "expense_reject" => Some("Rejects the claim and tells TeamCraft.".into()),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use craft_biz_ui::app::Shell;

    fn suite(tag: &str) -> (PathBuf, SpendSuite) {
        let dir =
            std::env::temp_dir().join(format!("spendcraft-suite-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let s = SpendSuite::open(dir.join("spend.db")).unwrap();
        (dir, s)
    }

    #[test]
    fn every_tool_has_a_place_in_the_window() {
        let (dir, s) = suite("coverage");
        craft_biz_ui::coverage::check(&s.tools(), COVERAGE).unwrap();
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn shell_smoke_passes_and_the_rail_has_every_tab() {
        let (dir, s) = suite("smoke");
        assert_eq!(s.nav(&Frame::idle()).len(), VIEWS.len());
        let mut sh = Shell::new(s, None);
        let v = sh.smoke().unwrap();
        assert!(v.to_string().contains("total_claims"), "{v}");
        drop(sh);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tool_call_shows_up_in_the_window_at_once() {
        let (dir, mut s) = suite("call");
        let before = s.app.claims.len();
        s.call(
            "expense_submit",
            &json!({"id": "EXP-MOCK", "employee_id": "E-1", "employee_name": "Joe Mocky (mock)", "category": "travel", "amount_cents": 4200}),
        )
        .unwrap();
        assert_eq!(s.app.claims.len(), before + 1);
        assert!(s.call("spend_nope", &json!({})).is_err());
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
