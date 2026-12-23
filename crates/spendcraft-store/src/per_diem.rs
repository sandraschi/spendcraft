//! Austrian day and night rates for trips abroad.
//!
//! The table is the one the Austrian chamber of commerce publishes for the
//! wage-tax exemption (regulation BGBl. 483/1993 as amended by BGBl. II
//! Nr. 434/2001, set from the federal travel-fee rules), page
//! wko.at/oe/entlohnung/auslandsreise-kostensaetze, as it stood on
//! 1 January 2026, read on 23 December 2026. Every row of that page is here
//! and no other. A collective agreement may grant different amounts.

use serde::{Deserialize, Serialize};

/// Where the foreign table comes from and when it was read.
pub const FOREIGN_RATES_AS_OF: &str = "checked=2026-12-23; table=wko.at/oe/entlohnung/auslandsreise-kostensaetze stand 2026-01-01; regulation=BGBl. 483/1993 idF BGBl. II Nr. 434/2001";

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PerDiemRates {
    /// ISO country code; a city or border row adds a suffix (`GB-LON`).
    pub country_code: &'static str,
    /// Name as printed in the table.
    pub country_name: &'static str,
    /// Full day, in cents.
    pub daily_cents: i64,
    /// One night without a receipt, in cents.
    pub night_cents: i64,
}

const fn r(code: &'static str, name: &'static str, day: i64, night: i64) -> PerDiemRates {
    PerDiemRates {
        country_code: code,
        country_name: name,
        daily_cents: day,
        night_cents: night,
    }
}

/// Rows ending in `-BORDER` are places within 15 km of the border, as the
/// table defines "Grenzort".
pub const BMF_PER_DIEM_RATES: &[PerDiemRates] = &[
    // Current domestic figures for display. The calculators take the
    // domestic row from at_travel_rates_on(trip day) instead.
    r("AT", "Österreich (Inland)", 3000, 1700),
    // Europa
    r("AL", "Albanien", 2790, 2090),
    r("BY", "Belarus", 3680, 3100),
    r("BE", "Belgien", 3530, 2270),
    r("BE-BRU", "Belgien: Brüssel", 4140, 3200),
    r("BA", "Bosnien und Herzegowina", 3100, 2330),
    r("BG", "Bulgarien", 3100, 2270),
    r("DK", "Dänemark", 4140, 4140),
    r("DE", "Deutschland", 3530, 2790),
    r("DE-BORDER", "Deutschland: Grenzort", 3070, 1810),
    r("EE", "Estland", 3680, 3100),
    r("FI", "Finnland", 4140, 4140),
    r("FR", "Frankreich", 3270, 2400),
    r("FR-PAR", "Frankreich: Paris/Straßburg", 3580, 3270),
    r("GR", "Griechenland", 2860, 2330),
    r("GB", "Großbritannien und Nordirland", 3680, 3640),
    r("GB-LON", "Großbritannien: London", 4140, 4140),
    r("IE", "Irland", 3680, 3310),
    r("IS", "Island", 3790, 3140),
    r("IT", "Italien", 3580, 2790),
    r("IT-ROM", "Italien: Rom/Mailand", 4060, 3640),
    r("IT-BORDER", "Italien: Grenzorte", 3070, 1810),
    r("YU", "Jugoslawien", 3100, 2330),
    r("HR", "Kroatien", 3100, 2330),
    r("LV", "Lettland", 3680, 3100),
    r("LI", "Liechtenstein", 3070, 1810),
    r("LT", "Litauen", 3680, 3100),
    r("LU", "Luxemburg", 3530, 2270),
    r("MT", "Malta", 3010, 3010),
    r("MD", "Moldau", 3680, 3100),
    r("NL", "Niederlande", 3530, 2790),
    r("NO", "Norwegen", 4290, 4140),
    r("PL", "Polen", 3270, 2510),
    r("PT", "Portugal", 2790, 2270),
    r("RO", "Rumänien", 3680, 2730),
    r("RU", "Russische Föderation", 3680, 3100),
    r("RU-MOW", "Russ. Föderation: Moskau", 4060, 3100),
    r("SE", "Schweden", 4290, 4140),
    r("CH", "Schweiz", 3680, 3270),
    r("CH-BORDER", "Schweiz: Grenzorte", 3070, 1810),
    r("SK", "Slowakei", 2790, 1590),
    r("SK-BTS", "Slowakei: Bratislava", 3100, 2440),
    r("SI", "Slowenien", 3100, 2330),
    r("SI-BORDER", "Slowenien: Grenzorte", 2790, 1590),
    r("ES", "Spanien", 3420, 3050),
    r("CZ", "Tschechien", 3100, 2440),
    r("CZ-BORDER", "Tschechien: Grenzorte", 2790, 1590),
    r("TR", "Türkei", 3100, 3640),
    r("UA", "Ukraine", 3680, 3100),
    r("HU", "Ungarn", 2660, 2660),
    r("HU-BUD", "Ungarn: Budapest", 3100, 2660),
    r("HU-BORDER", "Ungarn: Grenzorte", 2660, 1810),
    r("CY", "Zypern", 2860, 3050),
    // Afrika
    r("EG", "Ägypten", 3790, 4140),
    r("DZ", "Algerien", 4140, 2700),
    r("AO", "Angola", 4360, 4140),
    r("ET", "Äthiopien", 3790, 4140),
    r("BJ", "Benin", 3620, 2660),
    r("BF", "Burkina Faso", 3920, 2110),
    r("BI", "Burundi", 3790, 3790),
    r("CI", "Côte d'Ivoire", 3920, 3200),
    r("CD", "Demokratische Rep. Kongo", 4730, 3310),
    r("DJ", "Dschibuti", 4580, 4730),
    r("GA", "Gabun", 4580, 3990),
    r("GM", "Gambia", 4360, 3010),
    r("GH", "Ghana", 4360, 3010),
    r("GN", "Guinea", 4360, 3010),
    r("CM", "Kamerun", 4580, 2530),
    r("CV", "Kap Verde", 2790, 1960),
    r("KE", "Kenia", 3490, 3200),
    r("LR", "Liberia", 3920, 4140),
    r("LY", "Libyen", 4360, 3640),
    r("MG", "Madagaskar", 3640, 3640),
    r("MW", "Malawi", 3270, 3270),
    r("ML", "Mali", 3920, 3120),
    r("MA", "Marokko", 3270, 2180),
    r("MR", "Mauretanien", 3380, 3120),
    r("MU", "Mauritius", 3640, 3640),
    r("MZ", "Mosambik", 4360, 4140),
    r("NA", "Namibia", 3490, 3400),
    r("NE", "Niger", 3920, 2110),
    r("NG", "Nigeria", 3920, 3420),
    r("CG", "Republik Kongo", 3920, 2680),
    r("RW", "Ruanda", 3790, 3790),
    r("ZM", "Sambia", 3710, 3400),
    r("SN", "Senegal", 4930, 3120),
    r("SC", "Seychellen", 3640, 3640),
    r("SL", "Sierra Leone", 4360, 3420),
    r("ZW", "Simbabwe", 3710, 3400),
    r("SO", "Somalia", 3270, 2900),
    r("ZA", "Südafrika", 3490, 3400),
    r("SD", "Sudan", 4360, 4140),
    r("TZ", "Tansania", 4360, 3200),
    r("TG", "Togo", 3620, 2660),
    r("TD", "Tschad", 3620, 2660),
    r("TN", "Tunesien", 3620, 2920),
    r("UG", "Uganda", 4140, 3200),
    r("CF", "Zentralafrik. Republik", 3920, 2900),
    // Amerika
    r("AR", "Argentinien", 3310, 4730),
    r("BS", "Bahamas", 4800, 3050),
    r("BB", "Barbados", 5100, 4360),
    r("BO", "Bolivien", 2660, 2510),
    r("BR", "Brasilien", 3310, 3640),
    r("CL", "Chile", 3750, 3640),
    r("CR", "Costa Rica", 3180, 3180),
    r("DO", "Dominikanische Republik", 3920, 4360),
    r("EC", "Ecuador", 2660, 2160),
    r("SV", "El Salvador", 3180, 2620),
    r("GT", "Guatemala", 3180, 3180),
    r("GY", "Guyana", 3920, 3420),
    r("HT", "Haiti", 3920, 2770),
    r("HN", "Honduras", 3180, 2700),
    r("JM", "Jamaika", 4710, 4710),
    r("CA", "Kanada", 4100, 3420),
    r("CO", "Kolumbien", 3310, 3510),
    r("CU", "Kuba", 5410, 2770),
    r("MX", "Mexiko", 4100, 3640),
    r("NI", "Nicaragua", 3180, 3640),
    r("AN", "Niederländische Antillen", 4360, 2770),
    r("PA", "Panama", 4360, 3640),
    r("PY", "Paraguay", 3310, 2510),
    r("PE", "Peru", 3310, 2510),
    r("SR", "Suriname", 3920, 2510),
    r("TT", "Trinidad, Tobago", 5100, 4360),
    r("UY", "Uruguay", 3310, 2510),
    r("US", "USA", 5230, 4290),
    r("US-NYC", "USA: New York/Washington", 6540, 5100),
    r("VE", "Venezuela", 3920, 3510),
    // Asien
    r("AF", "Afghanistan", 3180, 2770),
    r("AM", "Armenien", 3680, 3100),
    r("AZ", "Aserbaidschan", 3680, 3100),
    r("BH", "Bahrein", 5410, 3750),
    r("BD", "Bangladesch", 3180, 3420),
    r("BN", "Brunei", 3310, 4210),
    r("CN", "China", 3510, 3050),
    r("GE", "Georgien", 3680, 3100),
    r("HK", "Hongkong", 4640, 3790),
    r("IN", "Indien", 3180, 3990),
    r("ID", "Indonesien", 3920, 3200),
    r("IQ", "Irak", 5410, 3640),
    r("IR", "Iran", 3710, 2900),
    r("IL", "Israel", 3710, 3250),
    r("JP", "Japan", 6560, 4290),
    r("YE", "Jemen", 5410, 3750),
    r("JO", "Jordanien", 3710, 3250),
    r("KH", "Kambodscha", 3140, 3140),
    r("KZ", "Kasachstan", 3680, 3100),
    r("QA", "Katar", 5410, 3750),
    r("KG", "Kirgisistan", 3680, 3100),
    r("KP", "Korea, Dem. Volksrepublik", 3250, 3250),
    r("KR", "Korea, Republik", 4530, 3250),
    r("KW", "Kuwait", 5410, 3750),
    r("LA", "Laos", 3140, 3140),
    r("LB", "Libanon", 3180, 3510),
    r("MY", "Malaysia", 4360, 4510),
    r("MN", "Mongolei", 2940, 2940),
    r("MM", "Myanmar", 2940, 2940),
    r("NP", "Nepal", 3180, 3420),
    r("OM", "Oman", 5410, 3750),
    r("PK", "Pakistan", 2770, 2510),
    r("PH", "Philippinen", 3250, 3250),
    r("SA", "Saudi-Arabien", 5410, 3750),
    r("SG", "Singapur", 4360, 4470),
    r("LK", "Sri Lanka", 3180, 3270),
    r("SY", "Syrien", 3270, 2900),
    r("TJ", "Tadschikistan", 3680, 3100),
    r("TW", "Taiwan", 3920, 3750),
    r("TH", "Thailand", 3920, 4210),
    r("TM", "Turkmenistan", 3680, 3100),
    r("UZ", "Usbekistan", 3680, 3100),
    r("AE", "Ver. Arabische Emirate", 5410, 3750),
    r("VN", "Vietnam", 3140, 3140),
    // Australien
    r("AU", "Australien", 4730, 3990),
    r("NZ", "Neuseeland", 3250, 3640),
];

/// The row for a code, in any letter case.
pub fn per_diem_rates(code: &str) -> Option<PerDiemRates> {
    let code = code.trim();
    BMF_PER_DIEM_RATES
        .iter()
        .find(|row| row.country_code.eq_ignore_ascii_case(code))
        .copied()
}
