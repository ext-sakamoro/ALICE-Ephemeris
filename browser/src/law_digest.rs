//! The SHA-256 helpers of the Law identifier checks (tests/law_ids*.rs), shared by the native
//! test runs and this browser build: the test files import them as
//! `alice_ephemeris_browser::law_digest`, so both runs hash with the same code.
//!
//! Author: Moroya Sakamoto

use sha2::{Digest, Sha256};

/// Lower-case hex of `b`.
#[must_use]
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// SHA-256 of `bytes`, as lower-case hex.
#[must_use]
pub fn digest(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The bytes a Law's data takes for the `alice-det-math` functions it computes with: for each entry of
/// `pins`, the name length (`u32` big-endian), the name and the digest.
#[must_use]
pub fn det_math_data(pins: &[(&str, [u8; 32])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, digest) in pins {
        out.extend((name.len() as u32).to_be_bytes());
        out.extend(name.as_bytes());
        out.extend(digest);
    }
    out
}

/// SHA-256 over a fixed prefix, the Law's name, its data, the reference grid's input pin and
/// the reference output digest (the rule every Law identifier in `law::ALL` follows).
///
/// # Panics
///
/// When nothing is folded: `data` is empty, the grid's count is 0, or the grid's input hash
/// or the reference digest is not a 64-digit lower-case hex SHA-256 (an empty constant
/// would otherwise give an identifier that looks like any other).
#[must_use]
pub fn law_id(name: &str, data: &[u8], grid: (&str, usize), reference: &str) -> [u8; 32] {
    assert!(
        !data.is_empty(),
        "{name}: no data folded into the identifier"
    );
    assert!(
        grid.1 > 0 && is_sha256_hex(grid.0),
        "{name}: the reference grid is not pinned ({:?}, {})",
        grid.0,
        grid.1
    );
    assert!(
        is_sha256_hex(reference),
        "{name}: the reference digest is not pinned ({reference:?})"
    );
    let mut h = Hasher::new();
    h.update(b"alice-ephemeris law v1\0");
    h.update(name.as_bytes());
    h.update([0]);
    h.update((data.len() as u64).to_le_bytes());
    h.update(data);
    h.update(grid.0.as_bytes());
    h.update((grid.1 as u64).to_le_bytes());
    h.update(reference.as_bytes());
    h.finalize()
}

/// 64 lower-case hex digits, as [`hex`] writes a SHA-256.
fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// An incremental SHA-256 that counts the bytes it consumed.
#[derive(Default)]
pub struct Hasher {
    sha: Sha256,
    len: u64,
}

impl Hasher {
    /// An empty hash.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Append `bytes`.
    pub fn update(&mut self, bytes: impl AsRef<[u8]>) {
        let bytes = bytes.as_ref();
        self.len += bytes.len() as u64;
        self.sha.update(bytes);
    }

    /// Number of bytes appended so far (what a check compared, as opposed to how many times
    /// its loop ran).
    #[must_use]
    pub fn len(&self) -> u64 {
        self.len
    }

    /// Nothing appended yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The digest of everything appended.
    #[must_use]
    pub fn finalize(self) -> [u8; 32] {
        self.sha.finalize().into()
    }
}
