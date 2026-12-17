/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The rules of the 2.4 GHz band by country.
 */

use devkit::device::wireless::wifi::Country;
use devkit::hal::wlan::Secondary;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rules {
    /// Channels from 1 to this one.
    pub last: u8,
    /// EIRP, in dBm.
    pub max_dbm: i8,
}

/// What holds everywhere.
pub const WORLD: Rules = Rules { last: 11, max_dbm: 20 };

const fn rules(last: u8, max_dbm: i8) -> Rules {
    Rules { last, max_dbm }
}

const COUNTRIES: [(Rules, &[[u8; 2]]); 8] = [
    (rules(13, 20), &[
        *b"JP", *b"KP", *b"TG", *b"EU", *b"AD", *b"AE", *b"AF", *b"AI", *b"AL", *b"AM", *b"AN", *b"AR", *b"AT",
        *b"AW", *b"AZ", *b"BA", *b"BB", *b"BD", *b"BE", *b"BF", *b"BG", *b"BH", *b"BL", *b"BN", *b"BO", *b"BS",
        *b"BT", *b"BW", *b"BY", *b"CF", *b"CH", *b"CI", *b"CL", *b"CN", *b"CO", *b"CX", *b"CY", *b"CZ", *b"DE",
        *b"DK", *b"DZ", *b"EE", *b"EG", *b"ES", *b"ET", *b"FI", *b"FO", *b"FR", *b"GB", *b"GE", *b"GF", *b"GH",
        *b"GI", *b"GL", *b"GP", *b"GR", *b"HN", *b"HR", *b"HU", *b"IE", *b"IL", *b"IM", *b"IR", *b"IS", *b"IT",
        *b"JM", *b"JO", *b"KH", *b"KN", *b"KW", *b"KZ", *b"LB", *b"LC", *b"LI", *b"LK", *b"LS", *b"LT", *b"LU",
        *b"LV", *b"MA", *b"MC", *b"MD", *b"ME", *b"MF", *b"MK", *b"MN", *b"MQ", *b"MR", *b"MT", *b"MU", *b"MV",
        *b"MW", *b"MX", *b"NA", *b"NG", *b"NL", *b"NO", *b"NP", *b"OM", *b"PE", *b"PF", *b"PG", *b"PH", *b"PL",
        *b"PM", *b"PT", *b"PY", *b"QA", *b"RE", *b"RO", *b"RS", *b"RU", *b"RW", *b"SA", *b"SE", *b"SI", *b"SK",
        *b"SM", *b"SN", *b"SR", *b"SV", *b"SX", *b"SY", *b"TC", *b"TD", *b"TH", *b"TN", *b"TR", *b"TT", *b"TZ",
        *b"UA", *b"UG", *b"UY", *b"UZ", *b"VA", *b"VC", *b"VU", *b"WF", *b"WS", *b"YE", *b"YT", *b"ZA", *b"ZW",
    ]),
    (rules(13, 23), &[*b"CU", *b"KR", *b"MO", *b"SG", *b"VN"]),
    (rules(13, 36), &[*b"AU", *b"CA", *b"CR", *b"HK", *b"NZ", *b"PA"]),
    (rules(13, 30), &[*b"BR", *b"BZ", *b"EC", *b"GY", *b"IN", *b"KY", *b"TW", *b"VE", *b"PK"]),
    (rules(11, 30), &[
        *b"AS", *b"BM", *b"DM", *b"DO", *b"FM", *b"GD", *b"GU", *b"HT", *b"MH", *b"MP", *b"NI", *b"PR", *b"PW",
        *b"US", *b"VI",
    ]),
    (rules(13, 26), &[*b"GT", *b"ID", *b"MY"]),
    (rules(13, 33), &[*b"KE"]),
    (rules(11, 20), &[*b"01"]),
];

/// Of a country by its ISO 3166 code, on channels 1 to 13.
pub fn of(code: [u8; 2]) -> Option<Rules> {
    COUNTRIES.iter().find(|(_, codes)| codes.contains(&code)).map(|(rules, _)| *rules)
}

/// Whether a 40 MHz channel stays within the rules.
pub fn allows_40(rules: Rules, channel: u8, secondary: Secondary) -> bool {
    match secondary {
        Secondary::None => false,
        Secondary::Above => channel + 4 <= rules.last,
        Secondary::Below => channel >= 5 && channel <= rules.last,
    }
}

/// Those of the country set, else, with `AUTO`, those of the country of the
/// AP.
pub fn select(set: Country, ap: Option<[u8; 2]>) -> Rules {
    if set != Country::AUTO {
        return of(set.0).unwrap_or(WORLD);
    }
    ap.and_then(of).unwrap_or(WORLD)
}
