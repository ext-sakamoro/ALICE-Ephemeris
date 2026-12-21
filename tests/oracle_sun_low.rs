//! Oracle: the low-precision sky (`sun_low`) against the crate's full path
//! (`horizon::sky_at_unix_ms`: IAU 2006/2000A, EPV00, Moon98).
//!
//! The low path is for a page's first frame: the Sun from the USNO closed form
//! ("Computing Approximate Solar Coordinates", aa.usno.navy.mil/faq/sun_approx,
//! "to an accuracy of about 1 arcminute within two centuries of 2000"), the
//! Moon from Moon98 left in the mean ecliptic of date, both turned to the
//! horizon through the mean equator of date and GMST (USNO "Computing
//! Approximate Sidereal Time", aa.usno.navy.mil/faq/GAST) with no nutation
//! and no tables. It matches the full path's geometry: no refraction, the same
//! site parallax, zero pole coordinates and no aberration (the USNO longitude
//! is apparent, so the constant of aberration is added back).
//!
//! The bounds are derived before the run, against the full path (not DE405):
//!
//! | term                                   | degrees |
//! |----------------------------------------|---------|
//! | the USNO Sun formula                   | 0.0167  |
//! | true vs mean pole (no nutation)        | 0.0032  |
//! | GMST formula (≤ 0.432 s, 2000–2100)    | 0.0018  |
//! | pole coordinates (0 on both sides)     | 0       |
//! | Sun total (bound 0.025)                | 0.0217  |
//! | Moon: pole + GMST (bound 0.01)         | 0.0050  |
//!
//! The phase angle differs by at most the sum of the two directions' bounds,
//! so the illuminated fraction `(1 + cos i) / 2` differs by at most
//! `0.035° / 2` in radians.
//!
//! Author: Moroya Sakamoto

use std::io::Write;

use alice_det_math::{atan2_64, max64, sin_cos64, sqrt64};
use alice_ephemeris::horizon::{sky_at_unix_ms, Horizontal, Site};
use alice_ephemeris::sun_low::{
    sky_low_at_unix_ms, sun_distance_au, sun_geometric_longitude_deg, usno_apparent_longitude_deg,
};

const DEG: f64 = core::f64::consts::PI / 180.0;
/// The Sun's bound against the full path, degrees (derived above).
const SUN_BOUND_DEG: f64 = 0.025;
/// The Moon's bound against the full path, degrees (derived above).
const MOON_BOUND_DEG: f64 = 0.01;
/// The constant of aberration at J2000.0, arcseconds (Astronomical Almanac,
/// Selected Astronomical Constants, K7: "κ = 20″·495 51").
const KAPPA_ARCSEC: f64 = 20.495_51;

/// 1960-01-01T00:00Z and 2100-12-31T00:00Z as Unix ms: the UTC start and the
/// end of the full models' fitted span.
const FROM_MS: i64 = -315_619_200_000;
const TO_MS: i64 = 4_133_894_400_000;
/// Instants in the sweep. The step is not a whole number of days or hours, so
/// the instants walk through every time of day and season.
const INSTANTS: i64 = 1_500;

/// Sites (latitude, longitude in degrees): both hemispheres, the equator, a
/// polar-circle site and both signs of longitude.
const SITES: [(f64, f64); 6] = [
    (35.68, 139.69),
    (0.0, 0.0),
    (69.65, 18.96),
    (-33.87, 151.21),
    (51.48, -0.0015),
    (-22.9, -43.2),
];

/// The angle between two directions on the sky, degrees.
fn separation_deg(a: &Horizontal, b: &Horizontal) -> f64 {
    let v = |h: &Horizontal| {
        let (sa, ca) = sin_cos64(h.altitude);
        let (sz, cz) = sin_cos64(h.azimuth);
        [ca * cz, ca * sz, sa]
    };
    let (p, q) = (v(a), v(b));
    let cross = [
        p[1] * q[2] - p[2] * q[1],
        p[2] * q[0] - p[0] * q[2],
        p[0] * q[1] - p[1] * q[0],
    ];
    let s = sqrt64(cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]);
    let c = p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    atan2_64(s, c) / DEG
}

#[test]
fn low_sky_stays_within_its_bounds_of_the_full_path() {
    let step = (TO_MS - FROM_MS) / INSTANTS;
    let (mut sun_n, mut moon_n, mut phase_n) = (0u32, 0u32, 0u32);
    let (mut sun_max, mut moon_max, mut phase_max) = (0.0f64, 0.0f64, 0.0f64);
    let (mut sun_at, mut moon_at) = ((0i64, 0usize), (0i64, 0usize));
    let phase_bound = (SUN_BOUND_DEG + MOON_BOUND_DEG) * DEG / 2.0;
    for k in 0..INSTANTS {
        let ms = FROM_MS + k * step + (k * 3_607_123) % 86_400_000;
        for (i, &(lat, lon)) in SITES.iter().enumerate() {
            let site = Site {
                latitude: lat * DEG,
                longitude: lon * DEG,
                height: 0.0,
            };
            let full = sky_at_unix_ms(ms, &site).expect("full sky");
            let low = sky_low_at_unix_ms(ms, &site).expect("low sky");
            let s = separation_deg(&full.sun, &low.sun);
            sun_n += 1;
            if s > sun_max {
                sun_max = s;
                sun_at = (ms, i);
            }
            if full.moon.altitude > 0.0 {
                let m = separation_deg(&full.moon, &low.moon);
                moon_n += 1;
                if m > moon_max {
                    moon_max = m;
                    moon_at = (ms, i);
                }
            }
            let p =
                (full.moon_phase.illuminated_fraction - low.moon_phase.illuminated_fraction).abs();
            phase_n += 1;
            phase_max = max64(phase_max, p);
        }
    }
    // written to the process's stderr, not through the test harness's capture, so a passing run shows the maxima
    let mut err = std::io::stderr();
    writeln!(
        err,
        "sun: {sun_n} compared, max {sun_max:.5}° at {} site {} (bound {SUN_BOUND_DEG}°)",
        sun_at.0, sun_at.1
    )
    .expect("write to stderr");
    writeln!(
        err,
        "moon above the horizon: {moon_n} compared, max {moon_max:.5}° at {} site {} (bound {MOON_BOUND_DEG}°)",
        moon_at.0, moon_at.1
    )
    .expect("write to stderr");
    writeln!(
        err,
        "illuminated fraction: {phase_n} compared, max {phase_max:.2e} (bound {phase_bound:.2e})"
    )
    .expect("write to stderr");
    assert!(sun_n > 0 && moon_n > 0 && phase_n > 0, "nothing compared");
    assert!(
        sun_max <= SUN_BOUND_DEG,
        "the Sun is {sun_max}° from the full path"
    );
    assert!(
        moon_max <= MOON_BOUND_DEG,
        "the Moon is {moon_max}° from the full path"
    );
    assert!(
        phase_max <= phase_bound,
        "the illuminated fraction is {phase_max} off"
    );
}

/// The USNO longitude at J2000.0 (D = 0) from the formula as printed, computed
/// here independently: L = q + 1.915 sin g + 0.020 sin 2g.
#[test]
fn usno_longitude_is_the_printed_formula() {
    let g = 357.529 * DEG;
    let q = 280.459;
    let want = q + 1.915 * sin_cos64(g).0 + 0.020 * sin_cos64(2.0 * g).0;
    let got = usno_apparent_longitude_deg(0.0);
    assert!(
        (got - want).abs() < 1e-9,
        "USNO L at D = 0: {got} vs {want}"
    );
    // and at D = 1, from the same printed formula
    let g1 = (357.529 + 0.985_600_28) * DEG;
    let want1 = 280.459 + 0.985_647_36 + 1.915 * sin_cos64(g1).0 + 0.020 * sin_cos64(2.0 * g1).0;
    let got1 = usno_apparent_longitude_deg(1.0);
    assert!(
        (got1 - want1).abs() < 1e-9,
        "USNO L at D = 1: {got1} vs {want1}"
    );
}

/// The add-back of aberration is exactly κ: the sweep's maximum alone could
/// miss its removal (0.0057° against a 0.0033° margin).
#[test]
fn geometric_longitude_adds_back_the_constant_of_aberration() {
    let mut compared = 0;
    for d in [-14_610.0, -3_652.5, 0.0, 9_131.25, 36_524.0] {
        // the two longitudes are reduced to [0, 360) on their own: take the difference into (−180, 180]
        let mut diff = sun_geometric_longitude_deg(d) - usno_apparent_longitude_deg(d);
        if diff > 180.0 {
            diff -= 360.0;
        } else if diff <= -180.0 {
            diff += 360.0;
        }
        let diff_arcsec = diff * 3600.0;
        assert!(
            (diff_arcsec - KAPPA_ARCSEC).abs() < 1e-6,
            "D = {d}: geometric − apparent = {diff_arcsec}″, want κ = {KAPPA_ARCSEC}″"
        );
        compared += 1;
    }
    assert!(compared > 0);
}

/// The distance is the printed formula: it moves the Sun only through its parallax (under
/// 0.0024° for any distance near 1 au), far below what the sweep resolves, so it is held
/// on its own here (D = 0 and D = 1, from the formula as USNO prints it).
#[test]
fn usno_distance_is_the_printed_formula() {
    for d in [0.0_f64, 1.0] {
        let g = (357.529 + 0.985_600_28 * d) * DEG;
        let want = 1.000_14 - 0.016_71 * sin_cos64(g).1 - 0.000_14 * sin_cos64(2.0 * g).1;
        let got = sun_distance_au(d);
        assert!(
            (got - want).abs() < 1e-12,
            "USNO R at D = {d}: {got} vs {want}"
        );
    }
}
