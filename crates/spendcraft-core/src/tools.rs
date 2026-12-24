//! SpendCraft's tool table: one list and one dispatcher for the MCP server,
//! the window's command palette and the chat dock.
//!
//! Before 2026-12-24 the MCP server listed five of the twelve tools it
//! advertised and answered four of them; a call to any other tool came back
//! as a success saying "unknown tool". Every tool here runs the same store
//! and service code as the CLI.

use crate::{ClaimStatus, SpendService, SpendStore};
use chrono::{Local, NaiveDate};
use craft_biz::mcp::tool;
use serde_json::{json, Value};

/// Tools that change nothing (the calculators only compute).
pub const READ_ONLY: &[&str] = &[
    "spend_stats",
    "expense_get",
    "expense_list",
    "calc_tagesdiaeten",
    "calc_kilometergeld",
    "calc_uk_amap",
    "calc_us_business_mileage",
    "export_sepa_reimbursement",
];

pub fn tools() -> Vec<Value> {
    let s = |d: &str| json!({"type": "string", "description": d});
    let i = |d: &str| json!({"type": "integer", "description": d});
    let n = |d: &str| json!({"type": "number", "description": d});
    let b = |d: &str| json!({"type": "boolean", "description": d});
    vec![
        tool(
            "spend_stats",
            "Expense claim totals and the approval queue",
            json!({}),
            &[],
        ),
        tool(
            "expense_submit",
            "Submit an expense claim (dated today)",
            json!({
                "id": s("Claim id, e.g. EXP-2026-014"),
                "employee_id": s("Employee id"),
                "employee_name": s("Employee name"),
                "category": s("Category, e.g. travel, meals, software"),
                "amount_cents": i("Gross amount in cents"),
                "tax_cents": i("VAT contained in the amount, cents (default 0)"),
                "iban": s("IBAN for the reimbursement"),
                "notes": s("Notes"),
            }),
            &["id", "employee_id", "employee_name", "category", "amount_cents"],
        ),
        tool(
            "expense_approve",
            "Approve a claim and send it on for booking",
            json!({"id": s("Claim id")}),
            &["id"],
        ),
        tool(
            "expense_reject",
            "Reject a claim, with a reason",
            json!({"id": s("Claim id"), "reason": s("Why it is rejected")}),
            &["id"],
        ),
        tool(
            "expense_get",
            "One claim in full",
            json!({"id": s("Claim id")}),
            &["id"],
        ),
        tool(
            "expense_list",
            "List claims, optionally of one status",
            json!({"status": s("submitted, approved, rejected or reimbursed")}),
            &[],
        ),
        tool(
            "calc_tagesdiaeten",
            "Austrian per diem (Sec. 26 EStG) for a trip of so many hours, in cents",
            json!({
                "hours": n("Trip length in hours"),
                "free_lunch": b("A lunch was provided"),
                "free_dinner": b("A dinner was provided"),
            }),
            &["hours"],
        ),
        tool(
            "calc_kilometergeld",
            "Austrian mileage allowance (Sec. 26 EStG), in cents",
            json!({"km": n("Kilometres driven"), "vehicle": s("car, motorcycle or bicycle (default car)")}),
            &["km"],
        ),
        tool(
            "calc_uk_amap",
            "HMRC approved mileage for tax year 2026 to 2027, in pence",
            json!({
                "miles": n("Miles driven"),
                "vehicle": s("car, motorcycle or bicycle (default car)"),
                "miles_already": n("Business miles already claimed this tax year"),
                "passengers": i("Colleagues carried"),
            }),
            &["miles"],
        ),
        tool(
            "calc_us_business_mileage",
            "IRS business standard mileage for a 2026 trip date, in cents",
            json!({"miles": n("Miles driven"), "date": s("Trip date YYYY-MM-DD")}),
            &["miles", "date"],
        ),
        tool(
            "export_sepa_reimbursement",
            "ISO 20022 pain.001 credit transfer XML for approved claims. Returns the XML; nothing is sent to a bank and no claim changes.",
            json!({
                "claim_ids": {"type": "array", "items": {"type": "string"}, "description": "Claims to pay"},
                "payer_name": s("Paying company"),
                "payer_iban": s("Paying account IBAN"),
                "payer_bic": s("Paying account BIC"),
            }),
            &["claim_ids", "payer_name", "payer_iban", "payer_bic"],
        ),
        tool(
            "inbox_drain",
            "Turn waiting TeamCraft travel events into expense claims",
            json!({}),
            &[],
        ),
    ]
    .into_iter()
    .map(|mut t| {
        let name = t["name"].as_str().unwrap_or_default().to_string();
        if READ_ONLY.contains(&name.as_str()) {
            t["annotations"] = json!({ "readOnlyHint": true });
        }
        t
    })
    .collect()
}

fn text<'a>(a: &'a Value, key: &str) -> Result<&'a str, String> {
    a.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("missing argument {key:?}"))
}

fn opt<'a>(a: &'a Value, key: &str) -> Option<&'a str> {
    a.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn number(a: &Value, key: &str) -> Result<f64, String> {
    let v = a
        .get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("missing number argument {key:?}"))?;
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(format!("{key} must be 0 or more"))
    }
}

fn to_json<T: serde::Serialize>(v: T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

/// Run one tool. An unknown tool or a bad argument is an error, never a
/// quiet success.
pub fn call(service: &SpendService, name: &str, a: &Value) -> Result<Value, String> {
    let store = service.store();
    let name = craft_biz::mcp::normalize_tool_name(name);
    match name.as_str() {
        "spend_stats" => to_json(store.stats().map_err(|e| e.to_string())?),
        "expense_submit" => {
            let amount = a
                .get("amount_cents")
                .and_then(Value::as_i64)
                .ok_or("missing whole-number argument \"amount_cents\"")?;
            let tax = a.get("tax_cents").and_then(Value::as_i64).unwrap_or(0);
            if amount <= 0 {
                return Err("amount_cents must be above 0".into());
            }
            if tax < 0 || tax > amount {
                return Err("tax_cents must be between 0 and amount_cents".into());
            }
            to_json(
                store
                    .submit_claim(
                        text(a, "id")?,
                        text(a, "employee_id")?,
                        text(a, "employee_name")?,
                        opt(a, "iban"),
                        text(a, "category")?,
                        amount,
                        tax,
                        Local::now().date_naive(),
                        None,
                        None,
                        opt(a, "notes"),
                    )
                    .map_err(|e| e.to_string())?,
            )
        }
        "expense_approve" => to_json(
            service
                .approve_claim(text(a, "id")?)
                .map_err(|e| e.to_string())?,
        ),
        "expense_reject" => to_json(
            service
                .reject_claim(text(a, "id")?, opt(a, "reason"))
                .map_err(|e| e.to_string())?,
        ),
        "expense_get" => to_json(store.get_claim(text(a, "id")?).map_err(|e| e.to_string())?),
        "expense_list" => {
            let status = match opt(a, "status") {
                Some(raw) => Some(
                    ClaimStatus::from_str_opt(&raw.to_lowercase())
                        .ok_or_else(|| format!("unknown status {raw:?}"))?,
                ),
                None => None,
            };
            to_json(store.list_claims(status).map_err(|e| e.to_string())?)
        }
        "calc_tagesdiaeten" => {
            let hours = number(a, "hours")?;
            let lunch = a
                .get("free_lunch")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let dinner = a
                .get("free_dinner")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let cents = SpendStore::calculate_tagesdiaeten(hours, lunch, dinner);
            Ok(
                json!({"hours": hours, "free_lunch": lunch, "free_dinner": dinner, "cents": cents, "currency": "EUR"}),
            )
        }
        "calc_kilometergeld" => {
            let km = number(a, "km")?;
            let vehicle = opt(a, "vehicle").unwrap_or("car");
            let cents = SpendStore::calculate_kilometergeld(km, vehicle);
            Ok(json!({"km": km, "vehicle": vehicle, "cents": cents, "currency": "EUR"}))
        }
        "calc_uk_amap" => {
            let miles = number(a, "miles")?;
            let already = match a.get("miles_already") {
                Some(v) if !v.is_null() => number(a, "miles_already")?,
                _ => 0.0,
            };
            let passengers = a.get("passengers").and_then(Value::as_i64).unwrap_or(0);
            to_json(
                SpendStore::calculate_uk_amap(
                    miles,
                    opt(a, "vehicle").unwrap_or("car"),
                    passengers,
                    already,
                )
                .map_err(|e| e.to_string())?,
            )
        }
        "calc_us_business_mileage" => {
            let miles = number(a, "miles")?;
            let on = NaiveDate::parse_from_str(text(a, "date")?, "%Y-%m-%d")
                .map_err(|e| format!("date must be YYYY-MM-DD: {e}"))?;
            to_json(
                SpendStore::calculate_us_business_mileage(miles, on).map_err(|e| e.to_string())?,
            )
        }
        "export_sepa_reimbursement" => {
            let ids: Vec<String> = a
                .get("claim_ids")
                .and_then(Value::as_array)
                .map(|v| {
                    v.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            if ids.is_empty() {
                return Err("claim_ids must list at least one claim".into());
            }
            let xml = store
                .export_sepa_reimbursement(
                    &ids,
                    text(a, "payer_name")?,
                    text(a, "payer_iban")?,
                    text(a, "payer_bic")?,
                )
                .map_err(|e| e.to_string())?;
            Ok(json!({"claims": ids.len(), "pain001_xml": xml}))
        }
        "inbox_drain" => {
            let r = service.drain_inbox().map_err(|e| e.to_string())?;
            Ok(json!({"processed": r.processed, "created_claims": r.created_claims}))
        }
        other => Err(format!("unknown tool {other:?}")),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn service() -> SpendService {
        SpendService::new(SpendStore::open_in_memory().unwrap(), None)
    }

    #[test]
    fn every_listed_tool_is_answered_and_unknown_ones_are_errors() {
        let s = service();
        for t in tools() {
            let name = t["name"].as_str().unwrap();
            match call(&s, name, &json!({})) {
                // Without arguments only the argument-free tools may succeed.
                Ok(_) => assert!(
                    ["spend_stats", "expense_list", "inbox_drain"].contains(&name),
                    "{name} ran without its arguments"
                ),
                Err(e) => assert!(
                    e.contains("missing") || e.contains("claim_ids"),
                    "{name}: {e}"
                ),
            }
        }
        assert!(call(&s, "spend_nope", &json!({})).is_err());
    }

    #[test]
    fn a_claim_is_submitted_listed_and_rejected() {
        let s = service();
        let c = call(
            &s,
            "expense_submit",
            &json!({"id": "EXP-M", "employee_id": "E-1", "employee_name": "Joe Mocky (mock)", "category": "travel", "amount_cents": 12000, "tax_cents": 2000}),
        )
        .unwrap();
        assert_eq!(c["id"], "EXP-M");
        assert!(call(
            &s,
            "expense_submit",
            &json!({"id": "EXP-N", "employee_id": "E-1", "employee_name": "Joe Mocky (mock)", "category": "travel", "amount_cents": 100, "tax_cents": 500}),
        )
        .is_err());
        assert_eq!(
            call(&s, "expense_list", &json!({}))
                .unwrap()
                .as_array()
                .map(Vec::len),
            Some(1)
        );
        assert!(call(&s, "expense_list", &json!({"status": "nope"})).is_err());
        call(
            &s,
            "expense_reject",
            &json!({"id": "EXP-M", "reason": "mock"}),
        )
        .unwrap();
        assert_eq!(
            call(&s, "expense_get", &json!({"id": "EXP-M"})).unwrap()["status"],
            "rejected"
        );
    }

    #[test]
    fn the_calculators_answer_with_amounts() {
        let s = service();
        let d = call(&s, "calc_tagesdiaeten", &json!({"hours": 12.0})).unwrap();
        assert!(d["cents"].as_i64().unwrap() > 0, "{d}");
        let k = call(&s, "calc_kilometergeld", &json!({"km": 100.0})).unwrap();
        assert!(k["cents"].as_i64().unwrap() > 0, "{k}");
        assert!(call(&s, "calc_kilometergeld", &json!({"km": -5.0})).is_err());
        assert!(call(&s, "calc_uk_amap", &json!({"miles": 100.0})).is_ok());
        assert!(call(
            &s,
            "calc_us_business_mileage",
            &json!({"miles": 10.0, "date": "2026-13-40"})
        )
        .is_err());
    }
}
