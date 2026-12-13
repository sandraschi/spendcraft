# SpendCraft PRD

## Part 1: What SpendCraft Is (For Founders & Friends)

Small-business spending adds up fast: train tickets, client coffees, cloud hosting bills, office supplies, and hardware orders. Without a clear routine, receipts end up crumpled in coat pockets and nobody knows whether a purchase was approved or within budget.

**SpendCraft** is a straightforward, local expense and spending-policy desk for small teams. You log purchases and receipts, check them against simple company spending rules (like per-purchase limits or required approvals), categorize what is tax-deductible, and hand clean, approved expense records straight over to your bookkeeping app.

**What SpendCraft deliberately does not do:** It does not issue corporate credit cards, pull money from your bank account, or file tax claims directly.

---

## Part 2: Engineering & Acceptance Specification

Status 13 November 2026.

## What it does

- Expense claims and trips in SQLite.
- Approve, reject, convert a trip to a claim, batch reimbursements.
- `calculate_kilometergeld` and `calculate_tagesdiaeten` in integer cents, with tests. Rates are dated by trip day (`at_travel_rates_on`): until 2024 car 42 c/km and EUR 26.40 per day; from 2025 car 50 c/km, passenger 15 c/km, EUR 30 per day, EUR 2.50 per started hour above 3 hours, EUR 15 off per free lunch or dinner, EUR 17 per night; from 1 July 2025 motorcycle and bicycle 25 c/km. `car_2026` is an old alias of `car`.
- `STATUTORY_RATES_AS_OF` names the compiled ruleset `at-estg-26` and says the Verordnung date is not in this repository.
- `calculate_uk_amap` is HMRC approved mileage for tax year 2026 to 2027 (`uk-amap-2026`): 55p per mile for a car or van on the first 10,000 business miles from 6 April 2026, then 25p, motorcycle 24p, bicycle 20p, and 5p per passenger mile for a car or van. The caller passes miles already paid in that tax year. Checked against GOV.UK on 13 November 2026.
- `calculate_us_business_mileage` is the IRS business standard mileage rate for a 2026 trip date (`us-irs-mileage-2026`): 72.5 cents per mile through 30 June 2026, then 76 cents. Charity and medical rates are not this function. Checked against irs.gov on 13 November 2026.
- `drain_inbox` turns a complete `travel.logged` event into a submitted claim. There is no draft status. A missing employee, country, or duration is rejected.
- `batch_reimburse` emits `reimbursement.batched` to buchcraft and billcraft. A core test checks both inboxes and the pain.001.001.03 payload.

## What it does not do yet

- Replace Expensify or Pleo.
- A UK or US subsistence table. `BMF_PER_DIEM_RATES` rows for GB and US stay Austrian foreign-travel day rates. They are not HMRC scale rates and they are not GSA per diem.
- Interface translations. That follows Storytold `craft-i18n` when a window needs it. The ruleset id is the jurisdiction switch, separate from the UI language.

## Done when

Mileage packs `uk-amap-2026` and `us-irs-mileage-2026` have their own ids and tests. A subsistence pack still needs its own published table. See `BACKOFFICE_THIN_RUNT_PLAN.md`.
