//! A low-precision sky for a page's first frame: the Sun and the Moon in a
//! site's sky with no series tables beyond the Moon's, so a build that calls
//! only this links neither EPV00, the IAU 2000A nutation series nor the TDB
//! series.
//!
//! - The Sun: the USNO closed form ("Computing Approximate Solar
//!   Coordinates", aa.usno.navy.mil/faq/sun_approx, "to an accuracy of about
//!   1 arcminute within two centuries of 2000"). Its longitude is apparent
//!   ("adjusted for aberration"); the constant of aberration κ = 20.49551″
//!   (Astronomical Almanac, Selected Astronomical Constants, K7) is added back
//!   so the direction is geometric, as [`crate::horizon::sky`] gives it.
//! - The Moon: [`crate::sunmoon::moon98`]'s series, left in the mean ecliptic
//!   and equinox of date.
//! - Both are turned to the mean equator of date by the IAU 2006 mean
//!   obliquity ([`crate::frames::obl06`]) and to the site by Greenwich mean
//!   sidereal time (IAU 1982, [`crate::frames::gmst82`]) with the same site
//!   parallax as the full path, no nutation, no refraction and zero pole
//!   coordinates.
//!
//! Against [`crate::horizon::sky_at_unix_ms`] the Sun stays within 0.025° and
//! the Moon within 0.01° over 1960–2100 (`tests/oracle_sun_low.rs`, which
//! derives the bounds). Every transcendental goes through alice-det-math, so
//! the bits are the same on every target.
//!
//! Author: Moroya Sakamoto

use alice_det_math::sin_cos64;

use crate::frames::{gmst82, obl06, rx, rz, IDENTITY};
use crate::horizon::{horizontal, phase_about, tt_ut1_at_unix_ms, Site, Sky};
use crate::jd::Jd2;
use crate::sunmoon::moon98_ecliptic_of_date;

const DD2R: f64 = core::f64::consts::PI / 180.0;
/// The constant of aberration at J2000.0, degrees (κ = 20.49551″).
const KAPPA_DEG: f64 = 20.495_51 / 3600.0;
/// JD of J2000.0.
const J2000: f64 = 2_451_545.0;
/// Mean anomaly g = `G0 + G1 d` (degrees, `d` days from J2000.0).
const G0: f64 = 357.529;
const G1: f64 = 0.985_600_28;
/// Mean longitude q = `Q0 + Q1 d` (degrees).
const Q0: f64 = 280.459;
const Q1: f64 = 0.985_647_36;
/// Equation of centre: `L = q + L1 sin g + L2 sin 2g`.
const L1: f64 = 1.915;
const L2: f64 = 0.020;
/// Distance: `R = R0 − R1 cos g − R2 cos 2g` (au).
const R0: f64 = 1.000_14;
const R1: f64 = 0.016_71;
const R2: f64 = 0.000_14;

/// Every number of the path, in this order: g, q, the equation of centre, the
/// distance and κ (degrees). The Law's identifier hashes their bits.
pub const LAW_CONSTANTS: [f64; 10] = [G0, G1, Q0, Q1, L1, L2, R0, R1, R2, KAPPA_DEG];

/// `x` degrees reduced to `[0, 360)`.
fn deg360(x: f64) -> f64 {
    let r = x % 360.0;
    if r < 0.0 {
        r + 360.0
    } else {
        r
    }
}

/// The Sun's mean anomaly g, degrees, `d` days from J2000.0.
fn mean_anomaly_deg(d: f64) -> f64 {
    deg360(G0 + G1 * d)
}

/// The Sun's geocentric apparent ecliptic longitude (degrees in `[0, 360)`)
/// `d` days from J2000.0, as the USNO formula prints it:
/// `L = q + 1.915 sin g + 0.020 sin 2g`.
pub fn usno_apparent_longitude_deg(d: f64) -> f64 {
    let g = mean_anomaly_deg(d) * DD2R;
    let q = deg360(Q0 + Q1 * d);
    let (s1, _) = sin_cos64(g);
    let (s2, _) = sin_cos64(2.0 * g);
    deg360(q + L1 * s1 + L2 * s2)
}

/// The Sun's geometric ecliptic longitude (degrees in `[0, 360)`): the USNO
/// apparent longitude with the constant of aberration added back.
pub fn sun_geometric_longitude_deg(d: f64) -> f64 {
    deg360(usno_apparent_longitude_deg(d) + KAPPA_DEG)
}

/// The Sun's geocentric distance (au) `d` days from J2000.0, USNO:
/// `R = 1.00014 − 0.01671 cos g − 0.00014 cos 2g`.
pub fn sun_distance_au(d: f64) -> f64 {
    let g = mean_anomaly_deg(d) * DD2R;
    let (_, c1) = sin_cos64(g);
    let (_, c2) = sin_cos64(2.0 * g);
    R0 - R1 * c1 - R2 * c2
}

/// The Sun's geometric geocentric position (au) in the mean ecliptic and
/// equinox of date at TT Julian date `tt` (ecliptic latitude 0, as USNO).
fn sun_ecliptic_of_date(tt: Jd2) -> [f64; 3] {
    let d = (tt.jd1 - J2000) + tt.jd2;
    let (s, c) = sin_cos64(sun_geometric_longitude_deg(d) * DD2R);
    let r = sun_distance_au(d);
    [r * c, r * s, 0.0]
}

/// The Sun and the Moon in `site`'s sky for a UTC time given as Unix
/// milliseconds, by the low-precision path (module doc). Times as
/// [`crate::horizon::sky_at_unix_ms`] takes them.
///
/// # Errors
///
/// As [`crate::horizon::sky_at_unix_ms`].
pub fn sky_low_at_unix_ms(unix_ms: i64, site: &Site) -> Result<Sky, crate::TimeError> {
    let (tt, ut1) = tt_ut1_at_unix_ms(unix_ms)?;
    let sun = sun_ecliptic_of_date(tt);
    let (moon, _) = moon98_ecliptic_of_date(tt);
    // mean ecliptic of date → mean equator of date → the site's meridian
    let mut m = IDENTITY;
    rx(-obl06(tt), &mut m);
    rz(gmst82(ut1), &mut m);
    let site_itrs = site.itrs();
    Ok(Sky {
        sun: horizontal(sun, &m, site, site_itrs),
        moon: horizontal(moon[0], &m, site, site_itrs),
        moon_phase: phase_about(sun, moon[0], [0.0, 0.0, 1.0]),
    })
}
