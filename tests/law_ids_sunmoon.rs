//! Semantics identifiers of the Sun and Moon Laws (the Earth's position and
//! velocity, ERFA `eraEpv00`; the Moon's, ERFA `eraMoon98`; the two in a
//! site's sky).
//!
//! Same rule as tests/law_ids.rs: an identifier is the SHA-256 of the Law's
//! name, its data, the alice-det-math `SEMANTICS_ID`, and the digest of its
//! outputs over a frozen reference grid whose inputs are pinned by their own
//! SHA-256 and count. The identifiers are in src/law.rs (`law::ALL`).
//!
//! Author: Moroya Sakamoto

use alice_ephemeris::horizon::{self, Site, WGS84_A, WGS84_F};
use alice_ephemeris::law::{
    self, Law, EARTH_EPV00, IAU2006_CIO, MOON_98, SUN_LOW_USNO, SUN_MOON_HORIZON, TEME_ITRS,
    TT_TAI, UTC_TAI,
};
use alice_ephemeris::sun_low::{sky_low_at_unix_ms, LAW_CONSTANTS};
use alice_ephemeris::sunmoon::{epv00, moon98};
use alice_ephemeris::Jd2;
use alice_ephemeris_browser::law_digest::{self, det_math_data, digest, hex, Hasher};

/// ERFA v2.0.1 sources of the tables (scripts/gen_sunmoon_tables.py).
const ERFA_EPV00: &str = "9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3 \
    4568b28026cd83800b4a4f66d44f8f3451d7306f1c3fcf7e4cd6bfeb206dde57";
const ERFA_MOON98: &str = "9915ba38c9365f8b0738269b8c2ac1fdd5f8dee3 \
    8633f78b8ec33132743596700fd3ecfbb2ebcb4e886894e377556de9655d1237";

const REFERENCE_JD_INPUTS: (&str, usize) = (
    "373b555ba15e913c9befff27ed54f8bcad2b7d970e535a1dfa93f31afb7c1842",
    795,
);
const REFERENCE_EARTH_EPV00: &str =
    "c631b28181bdd3874d24d0fb838a28ec148c697de17b5b6d07d16b174cfd3234";
const REFERENCE_SKY_INPUTS: (&str, usize) = (
    "1f9b539a71e69a6e37b93afd3e24b34d85670004d936cd4c67d2104a70742697",
    199,
);
const REFERENCE_SUN_MOON_HORIZON: &str =
    "961a3bb0587372d7f901110c42d1bc1f1d5d3d255dddce4d447b24e9cea5c362";
const REFERENCE_LOW_SKY_INPUTS: (&str, usize) = (
    "b06f5510cf416099129d38114088e7a8d0117b915a9c52efb960bdd5e32dd828",
    240,
);
const REFERENCE_SUN_LOW_USNO: &str =
    "578a651ce0d47c91d1be69162907a7917e67f1d4e355db5ef9ae025e56cbc28b";
const REFERENCE_MOON_98: &str = "fd4dce2892c8cc69351256aaa3354ea433369ed74722f275051e2749a6700bd8";

/// TDB (TT) two-part dates 1800..2200 every 211 days plus a varying fraction,
/// both orders of the parts on every 7th, and three dates out to 1000 and 3000.
fn reference_jd_inputs() -> Vec<Jd2> {
    let mut v = Vec::new();
    let mut day = -73_050.0;
    let mut k = 0u32;
    while day <= 73_050.0 {
        let frac = f64::from(k % 991) / 991.0;
        v.push(Jd2 {
            jd1: 2_451_545.0,
            jd2: day + frac,
        });
        if k % 7 == 0 {
            v.push(Jd2 {
                jd1: day + frac,
                jd2: 2_451_545.0,
            });
        }
        day += 211.0;
        k += 1;
    }
    for day in [-365_250.0, 0.5, 365_250.0] {
        v.push(Jd2 {
            jd1: 2_451_545.0,
            jd2: day,
        });
    }
    v
}

fn jd_input_bytes(v: &[Jd2]) -> Vec<u8> {
    v.iter()
        .flat_map(|d| [d.jd1.to_bits().to_le_bytes(), d.jd2.to_bits().to_le_bytes()].concat())
        .collect()
}

fn pv_bytes(pv: &[[f64; 3]; 2]) -> impl Iterator<Item = u8> + '_ {
    pv.iter().flatten().flat_map(|x| x.to_bits().to_le_bytes())
}

fn earth_outputs(v: &[Jd2]) -> Vec<u8> {
    let mut out = Vec::new();
    for &d in v {
        let e = epv00(d);
        out.extend(pv_bytes(&e.heliocentric));
        out.extend(pv_bytes(&e.barycentric));
        out.push(u8::from(e.in_range));
    }
    out
}

fn moon_outputs(v: &[Jd2]) -> Vec<u8> {
    v.iter()
        .flat_map(|&d| pv_bytes(&moon98(d).geocentric).collect::<Vec<u8>>())
        .collect()
}

/// Every 4th date of the JD grid at five sites (the poles, the equator, two
/// mid-latitudes, a height of 4 km), UT1 = TT − 69.184 s, pole coordinates of
/// the size of the real ones.
fn reference_sky_inputs() -> Vec<(Jd2, Jd2, f64, f64, Site)> {
    let sites = [
        (core::f64::consts::FRAC_PI_2, 0.0, 0.0),
        (-core::f64::consts::FRAC_PI_2, 1.0, 0.0),
        (0.0, -2.0, 0.0),
        (0.623, 2.438, 40.0),
        (-0.59, -1.2, 4_000.0),
    ];
    let mut v = Vec::new();
    for (k, d) in reference_jd_inputs().into_iter().step_by(4).enumerate() {
        let (lat, lon, h) = sites[k % sites.len()];
        let ut1 = Jd2 {
            jd1: d.jd1,
            jd2: d.jd2 - 69.184 / 86_400.0,
        };
        let xp = 1e-6 * ((k % 7) as f64 - 3.0) / 3.0;
        let yp = 2e-6 * ((k % 5) as f64 - 2.0) / 2.0;
        let site = Site {
            latitude: lat,
            longitude: lon,
            height: h,
        };
        v.push((d, ut1, xp, yp, site));
    }
    v
}

fn sky_input_bytes(v: &[(Jd2, Jd2, f64, f64, Site)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (tt, ut1, xp, yp, s) in v {
        for x in [
            tt.jd1,
            tt.jd2,
            ut1.jd1,
            ut1.jd2,
            *xp,
            *yp,
            s.latitude,
            s.longitude,
            s.height,
        ] {
            out.extend(x.to_bits().to_le_bytes());
        }
    }
    out
}

fn sky_outputs(v: &[(Jd2, Jd2, f64, f64, Site)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (tt, ut1, xp, yp, s) in v {
        let sky = horizon::sky(*tt, *ut1, *xp, *yp, s);
        for h in [sky.sun, sky.moon] {
            for x in [h.altitude, h.azimuth, h.distance] {
                out.extend(x.to_bits().to_le_bytes());
            }
        }
        let p = sky.moon_phase;
        out.extend(p.phase_angle.to_bits().to_le_bytes());
        out.extend(p.illuminated_fraction.to_bits().to_le_bytes());
        out.extend([u8::from(p.waxing)]);
        for x in s.itrs() {
            out.extend(x.to_bits().to_le_bytes());
        }
    }
    out
}

/// Unix-millisecond inputs of the low path (`sun_low::sky_low_at_unix_ms`): 240 instants
/// from 1972 to 2099 (a step of 193.7 days and an odd number of milliseconds) at six sites
/// (the poles, the equator, two mid-latitudes, a height of 4 km)
fn low_sky_inputs() -> Vec<(i64, Site)> {
    let sites = [
        (core::f64::consts::FRAC_PI_2, 0.0, 0.0),
        (-core::f64::consts::FRAC_PI_2, 1.0, 0.0),
        (0.0, -2.0, 0.0),
        (0.611, 2.440, 40.0),
        (-0.59, -1.2, 4_000.0),
        (1.2, -0.3, 0.0),
    ];
    let mut v = Vec::new();
    for k in 0..240i64 {
        // 63 072 000 000 = 1972-01-01
        let ms = 63_072_000_000 + k * 16_734_123_457;
        let (lat, lon, h) = sites[(k % 6) as usize];
        v.push((
            ms,
            Site {
                latitude: lat,
                longitude: lon,
                height: h,
            },
        ));
    }
    v
}

fn low_sky_input_bytes(v: &[(i64, Site)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (ms, s) in v {
        out.extend(ms.to_le_bytes());
        for x in [s.latitude, s.longitude, s.height] {
            out.extend(x.to_bits().to_le_bytes());
        }
    }
    out
}

fn low_sky_outputs(v: &[(i64, Site)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (ms, s) in v {
        let sky = sky_low_at_unix_ms(*ms, s).expect("a time after 1972");
        for h in [sky.sun, sky.moon] {
            for x in [h.altitude, h.azimuth, h.distance] {
                out.extend(x.to_bits().to_le_bytes());
            }
        }
        let p = sky.moon_phase;
        out.extend(p.phase_angle.to_bits().to_le_bytes());
        out.extend(p.illuminated_fraction.to_bits().to_le_bytes());
        out.extend([u8::from(p.waxing)]);
    }
    out
}

fn law_id(law: &Law, data: &[u8], grid: (&str, usize), reference: &str) -> [u8; 32] {
    law_digest::law_id(law.name, data, grid, reference)
}

#[test]
fn reference_grid_is_frozen() {
    reference_grid_is_frozen_check();
}

/// The check behind `reference_grid_is_frozen`, also run on wasm32-unknown-unknown by
/// `browser/` (scripts/run_browser_wasm.sh).
pub(crate) fn reference_grid_is_frozen_check() {
    let jd = reference_jd_inputs();
    let got = (digest(&jd_input_bytes(&jd)), jd.len());
    assert!(got.1 > 600, "{}", got.1);
    let sky = reference_sky_inputs();
    let got_sky = (digest(&sky_input_bytes(&sky)), sky.len());
    assert!(got_sky.1 > 150, "{}", got_sky.1);
    let low = low_sky_inputs();
    let got_low = (digest(&low_sky_input_bytes(&low)), low.len());
    assert!(got_low.1 > 200, "{}", got_low.1);
    assert_eq!(
        (got_low.0.as_str(), got_low.1),
        REFERENCE_LOW_SKY_INPUTS,
        "a reference grid changed:\nconst REFERENCE_LOW_SKY_INPUTS: (&str, usize) = (\"{}\", {});",
        got_low.0,
        got_low.1
    );
    assert_eq!(
        (got_sky.0.as_str(), got_sky.1),
        REFERENCE_SKY_INPUTS,
        "a reference grid changed:\nconst REFERENCE_SKY_INPUTS: (&str, usize) = (\"{}\", {});",
        got_sky.0,
        got_sky.1
    );
    assert_eq!(
        (got.0.as_str(), got.1),
        REFERENCE_JD_INPUTS,
        "a reference grid changed:\nconst REFERENCE_JD_INPUTS: (&str, usize) = (\"{}\", {});",
        got.0,
        got.1
    );
}

#[test]
fn reference_digests() {
    reference_digests_check();
}

/// The check behind `reference_digests`, also run on wasm32-unknown-unknown by
/// `browser/` (scripts/run_browser_wasm.sh).
pub(crate) fn reference_digests_check() {
    let jd = reference_jd_inputs();
    let cases = [
        ("EARTH_EPV00", earth_outputs(&jd), REFERENCE_EARTH_EPV00),
        ("MOON_98", moon_outputs(&jd), REFERENCE_MOON_98),
        (
            "SUN_MOON_HORIZON",
            sky_outputs(&reference_sky_inputs()),
            REFERENCE_SUN_MOON_HORIZON,
        ),
        (
            "SUN_LOW_USNO",
            low_sky_outputs(&low_sky_inputs()),
            REFERENCE_SUN_LOW_USNO,
        ),
    ];
    let mut bad = Vec::new();
    for (name, bytes, want) in &cases {
        assert!(!bytes.is_empty(), "{name}: no output");
        let got = digest(bytes);
        if got != *want {
            bad.push(format!("const REFERENCE_{name}: &str = \"{got}\";"));
        }
    }
    assert!(
        bad.is_empty(),
        "reference digests changed:\n{}",
        bad.join("\n")
    );
}

#[test]
fn semantics_ids() {
    semantics_ids_check();
}

fn det_math() -> Vec<u8> {
    det_math_data(alice_ephemeris::law::DET_MATH_PINS)
}

/// The check behind `semantics_ids`, also run on wasm32-unknown-unknown by
/// `browser/` (scripts/run_browser_wasm.sh).
pub(crate) fn semantics_ids_check() {
    let mut earth = ERFA_EPV00.as_bytes().to_vec();
    earth.extend(det_math());
    let mut moon = ERFA_MOON98.as_bytes().to_vec();
    moon.extend(det_math());
    // the Laws it builds on, and the ellipsoid
    let mut sky = Vec::new();
    for l in [EARTH_EPV00, MOON_98, IAU2006_CIO] {
        sky.extend(l.semantics_id);
    }
    sky.extend(WGS84_A.to_bits().to_le_bytes());
    sky.extend(WGS84_F.to_bits().to_le_bytes());
    sky.extend(det_math());
    // the Laws the low path builds on (time scales, Moon98, GMST, the obliquity's IAU 2006
    // frame), its numbers and the ellipsoid
    let mut low = Vec::new();
    for l in [UTC_TAI, TT_TAI, MOON_98, TEME_ITRS, IAU2006_CIO] {
        low.extend(l.semantics_id);
    }
    for x in LAW_CONSTANTS {
        low.extend(x.to_bits().to_le_bytes());
    }
    low.extend(WGS84_A.to_bits().to_le_bytes());
    low.extend(WGS84_F.to_bits().to_le_bytes());
    low.extend(det_math());
    // five identifiers, the path's numbers, the ellipsoid's two and the det-math pins: a
    // list folded short (or not at all) stops here instead of giving another identifier
    assert_eq!(
        low.len(),
        5 * 32 + LAW_CONSTANTS.len() * 8 + 2 * 8 + det_math().len(),
        "sun-low-usno: folded data"
    );
    assert_eq!(LAW_CONSTANTS.len(), 10, "sun-low-usno: the path's numbers");
    let cases = [
        (
            EARTH_EPV00,
            earth,
            REFERENCE_JD_INPUTS,
            REFERENCE_EARTH_EPV00,
        ),
        (MOON_98, moon, REFERENCE_JD_INPUTS, REFERENCE_MOON_98),
        (
            SUN_MOON_HORIZON,
            sky,
            REFERENCE_SKY_INPUTS,
            REFERENCE_SUN_MOON_HORIZON,
        ),
        (
            SUN_LOW_USNO,
            low,
            REFERENCE_LOW_SKY_INPUTS,
            REFERENCE_SUN_LOW_USNO,
        ),
    ];
    let mut bad = Vec::new();
    for (l, data, grid, reference) in &cases {
        let id = law_id(l, data, *grid, reference);
        if id != l.semantics_id {
            let bytes: Vec<String> = id.iter().map(|b| format!("0x{b:02x}")).collect();
            bad.push(format!("{}: [{}]", l.name, bytes.join(", ")));
        }
    }
    assert!(bad.is_empty(), "semantics ids changed:\n{}", bad.join("\n"));
    for l in [EARTH_EPV00, MOON_98, SUN_MOON_HORIZON, SUN_LOW_USNO] {
        assert!(law::ALL.contains(&l), "{} is not in law::ALL", l.name);
    }
}

/// The sky over Tokyo (35° N, 140° E, height 0) every minute from 2026-11-05 09:30 UTC, the
/// inputs of the browser lane's cost probe (`browser/`): `(tt, ut1)` for evaluation `i`
/// (UT1 taken as UTC, TT = UTC + 69.184 s).
pub(crate) fn bench_sky_input(i: u32) -> (Jd2, Jd2, Site) {
    let site = Site {
        latitude: 0.610_865_238_198_015_3,
        longitude: 2.443_460_952_792_061,
        height: 0.0,
    };
    let f = (34_200.0 + 60.0 * f64::from(i)) / 86_400.0;
    let ut1 = Jd2 {
        jd1: 2_461_349.5,
        jd2: f,
    };
    let tt = Jd2 {
        jd1: 2_461_349.5,
        jd2: f + 69.184 / 86_400.0,
    };
    (tt, ut1, site)
}

/// Number of `bench_sky_input` evaluations the digest covers.
pub(crate) const BENCH_SKY_COUNT: u32 = 2000;

/// SHA-256 of the bits of the Sun's and Moon's altitude and azimuth at every
/// `bench_sky_input`. A change detector shared by the native run and the browser build (both
/// run this check against the same value), so the browser build is held to the same bits;
/// the values themselves are checked against ERFA in tests/oracle_sunmoon.rs and
/// tests/oracle_horizon.rs.
const BENCH_SKY_DIGEST: &str = "1ca98d3b05233f202ab8073a33de129309e253b4a299e29809106749043e9428";

#[test]
fn bench_sky_digest() {
    bench_sky_digest_check();
}

/// The check behind `bench_sky_digest`, also run on wasm32-unknown-unknown by
/// `browser/` (scripts/run_browser_wasm.sh).
pub(crate) fn bench_sky_digest_check() {
    let mut h = Hasher::new();
    for i in 0..BENCH_SKY_COUNT {
        let (tt, ut1, site) = bench_sky_input(i);
        let s = horizon::sky(tt, ut1, 0.0, 0.0, &site);
        for v in [
            s.sun.altitude,
            s.sun.azimuth,
            s.moon.altitude,
            s.moon.azimuth,
        ] {
            h.update(v.to_bits().to_le_bytes());
        }
    }
    // what the digest actually consumed: four f64 per evaluation (an empty or short loop
    // would hash fewer bytes, and an empty hash has a digest too)
    assert!(!h.is_empty(), "nothing hashed");
    assert_eq!(
        h.len(),
        u64::from(BENCH_SKY_COUNT) * 4 * 8,
        "evaluations hashed"
    );
    assert_eq!(hex(&h.finalize()), BENCH_SKY_DIGEST);
}

/// Unix-millisecond inputs of `horizon::sky_at_unix_ms` (the entry a browser page calls with
/// its clock): twelve instants from 1972 to 2099 at five sites
fn unix_sky_inputs() -> Vec<(i64, Site)> {
    let sites = [
        (0.0, 0.0),
        (0.611, 2.440),
        (-0.59, -1.2),
        (1.2, -0.3),
        (-1.4, 3.0),
    ];
    let mut v = Vec::new();
    for k in 0..12i64 {
        // 63 072 000 000 = 1972-01-01; a step of 335.37 days and an odd number of milliseconds
        let ms = 63_072_000_000 + k * 28_975_968_123;
        let (lat, lon) = sites[(k % 5) as usize];
        v.push((
            ms,
            Site {
                latitude: lat,
                longitude: lon,
                height: 0.0,
            },
        ));
    }
    v
}

fn unix_sky_outputs(v: &[(i64, Site)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (ms, s) in v {
        let sky = horizon::sky_at_unix_ms(*ms, s).expect("a time after 1972");
        for h in [sky.sun, sky.moon] {
            for x in [h.altitude, h.azimuth, h.distance] {
                out.extend(x.to_bits().to_le_bytes());
            }
        }
    }
    out
}

/// The digest of `unix_sky_outputs(&unix_sky_inputs())` on every target
const REFERENCE_UNIX_SKY: &str = "bc912184882f5aa592aa7db166679f1bde84697fe75192880521f585a90bd318";

#[test]
fn unix_sky_digest() {
    unix_sky_digest_check();
}

/// The check behind `unix_sky_digest`, also run on wasm32-unknown-unknown by `browser/`
/// (scripts/run_browser_wasm.sh): the browser entry gives the same bits as the native one
pub(crate) fn unix_sky_digest_check() {
    let bytes = unix_sky_outputs(&unix_sky_inputs());
    assert_eq!(bytes.len(), 12 * 6 * 8, "outputs");
    let got = digest(&bytes);
    assert_eq!(
        got, REFERENCE_UNIX_SKY,
        "const REFERENCE_UNIX_SKY: &str = \"{got}\";"
    );
}
