# Changelog - SpendCraft

## Unreleased

- Fixed: six of the seven foreign day rates were wrong (Switzerland 42.40 instead of 36.80, Italy 36.00 instead of 35.80, Great Britain 40.00 instead of 36.80, Czechia 32.00 instead of 31.00, Hungary 29.00 instead of 26.60, USA 52.00 instead of 52.30). The table is now the one the Austrian chamber of commerce publishes, as of 1 January 2026: 173 rows with city and border rows and the night rate.
- Fixed: meals on a trip abroad were deducted by the German rule (breakfast, lunch, dinner each a share of the day rate). The Austrian rule applies: one meal paid by the employer changes nothing, lunch and dinner both paid leave one third, breakfast does not count. The breakfast tick box is gone.
- Fixed: a country without a rate was paid at the Austrian domestic rate without a word. It is now refused, in the calculator and for travel events from the bus.
- Fixed: part-day amounts abroad are twelfths of the day rate rounded to the cent, not a pre-rounded hourly figure.
- Known limit: the foreign table is the one in force now and is not chosen by trip day. The night rate is in the table but no calculator uses it yet.

## 0.2.0 - 2026-12-22

- Fixed: headings in the standalone window showed as empty boxes, because the window never loaded the shared fonts.
- Fixed: the standalone window never painted its background, so light mode showed dark text on black.
- Fixed: the MCP server reported version 0.1.0 whatever the real version was.
- MCP server: the protocol version is negotiated with the client instead of being hardcoded, so clients on an older protocol can connect.
- Shared window library updated to craft-biz v0.3.7.
- Uses the shared craft bus folder, so events from the other crafts arrive.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

### Added
- The window menu is File, Edit, View, Window, and Help. View switches the four tabs. `--smoke` checks the menu.
- `uk-amap-2026`: HMRC approved mileage for tax year 2026 to 2027. Car or van 55p per mile for the first 10,000 business miles from 6 April 2026, then 25p. Motorcycle 24p. Bicycle 20p. Passenger 5p per mile for a car or van. CLI `calc-uk`.
- `us-irs-mileage-2026`: IRS business standard mileage for a 2026 trip date. 72.5 cents per mile through 30 June 2026, 76 cents from 1 July 2026. CLI `calc-us`.

## [0.2.0] - 2026-11-11

### Added
- **Native GUI Overhaul**: Integrated `craft-biz-ui` sovereign design system into `spendcraft-app`:
  - 4 dedicated views: Claims Inbox, Fahrtenbuch (Trips), §26 EStG Engine, SEPA pain.001 Batches.
  - KPI tiles, high-contrast tone pills, and Austrian ONORM A 1080 currency formatting via `craft-biz::Money`.
  - Light/Dark mode toggle with persistent tokens.
- **Austrian Statutory Fahrtenbuch**:
  - `trips` table with start/destination, odometer, purpose, vehicle class, and passenger tracking.
  - Passenger surcharge (*Mitbeförderungszuschlag* +€0.05/km).
- **BMF Foreign Per Diem Rates (Auslandsreisesätze)**:
  - Rates for AT, DE, CH, IT, GB, CZ, HU, US with statutory deductions (breakfast 15%, lunch 50%, dinner 50%).
- **Austrian VAT / UStG Compliance**:
  - Tax keys `U20`, `U10`, `U13`, `NONE` with automatic *Kleinbetragsrechnung* check (< €400).
- **Webapp Companion Addon**:
  - React + Vite + Tailwind dashboard in `webapp/` running on registered fleet ports 11262/11263.
- **Fleet Contract**: Added `fleet-start.config.ps1` adhering to `operations/fleet.lock.json`.

## [0.1.0] - 2026-11-10

- Initial release with `spendcraft-store`, `spendcraft-core`, `spendcraft-mcp`, and minimal `spendcraft-app`.
