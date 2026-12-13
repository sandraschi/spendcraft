# SpendCraft Help

SpendCraft handles employee expense claims and travel costs for a small Austrian team: claims,
approvals, Kilometergeld and Tagesdiaeten under section 26 EStG, and SEPA files to pay the money
back. It does not issue cards, pull money from your account or file tax claims.

## Get Started

### First steps

1. **Start the window** with `.\start.ps1`.
2. **Submit a claim**: employee, category, amount in cents, input VAT, IBAN for the refund.
3. **Work out travel costs** with the calculators (kilometres, per diem).
4. **Approve or reject** each claim.
5. **Export the SEPA file** for the approved claims and upload it to your bank.

## Functions

- **Expense claims** with category, amount, input VAT split (20, 10, 13 percent, exempt) and the
  small-invoice check below EUR 400.
- **Approve, reject**, list and show claims.
- **Kilometergeld** by trip day (since July 2025: car 50 cents/km, bicycle and motorcycle 25, each passenger 15; 2024 trips use the 2024 rates).
- **Tagesdiaeten**: domestic and foreign per diems with meal deductions.
- **UK and US mileage** tables for 2026 (`calc-uk`, `calc-us`).
- **SEPA credit transfer** (`pain.001.001.03`) for reimbursements.
- **Inbox** for travel logged in other crafts.

## Usage (GUI, CLI & MCP)

### In the window

Claims by status, the claim detail with Approve and Reject, the calculators, and Exported
Batches with the SEPA XML of the last export.

### CLI

```powershell
spendcraft submit C-1 JM "Joe Mocky" travel 4800 --tax-cents 800 --iban AT00MOCK
spendcraft calc-km 120 --vehicle car
spendcraft approve C-1
spendcraft export-sepa
```

`spendcraft <command> --help` shows the arguments of each command.

### MCP

`spendcraft mcp` (or `.\start.ps1 -Mcp`) serves `expense_submit`, `expense_approve`,
`expense_reject`, `expense_list`, `calc_kilometergeld`, `calc_tagesdiaeten`, `calc_uk_amap`,
`calc_us_business_mileage`, `export_sepa_reimbursement` and `inbox_drain`.

## Tips & Tricks

- Amounts are in cents: `4800` is EUR 48.00.
- Use the calculators instead of typing travel amounts by hand.
- Batch reimbursements once a month instead of one transfer per claim.
- Keep the receipt reference in the notes.
- `.\start.ps1 -Smoke` checks the app without opening a window.

## Common Pitfalls & Safety

- **The SEPA file pays real money** once you upload it to the bank; check IBANs and amounts.
- **Rates are compiled in** (`at-estg-26`); the date of the Verordnung is not in this repository.
  Check the current rates before relying on them.
- **Claims from the inbox are submitted directly**; there is no draft status, so review them.
- **IBANs** of employees are stored in the local database; protect the file.
- This is a calculation aid, not tax advice.

## Planned Extensions

No open items in `docs/TIERED_PLAN.md` (as of 2026-12-13). The PRD says SpendCraft does not yet
replace Expensify or Pleo.

## Other Crafts

- **TeamCraft** travel (`travel.logged`) becomes a submitted claim when the event is complete.
- **BuchCraft** and **BillCraft** are sent reimbursement batches (`reimbursement.batched`); they
  do not apply these events yet (as of 2026-12-13).
- **SMBCraft** embeds SpendCraft for employee claims; company expenses go to BuchCraft there.
