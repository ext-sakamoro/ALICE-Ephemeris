# Changelog

All notable changes to this project are documented in this file. The format
is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Security
- serde / serde_core / serde_derive を 1.0.229 から 1.0.230 へ (1.0.229 が取り下げられた、Cargo.lock、他の依存は動かしていない)
- serde_json を 1.0.154 から 1.0.157 へ (RUSTSEC-2026-0649 / RUSTSEC-2026-0650、Cargo.lock 1 個、他の依存は動かしていない)

### Added
- `sun_low`: 低精度の空 `sky_low_at_unix_ms` (表を使わない) 太陽は USNO の閉じた式 (見かけの黄経、年周光行差の定数 κ = 20.49551″ を足し戻して幾何の黄経に)、月は `moon98` を当日の平均黄道で (`sunmoon::moon98_ecliptic_of_date`、`moon98` はこれに IAU 2006 の歳差の回転を掛けるだけで出力は bit で不変)、両方を IAU 2006 の平均黄道傾斜角と GMST (1982) で地平へ、章動なし 地心からの幾何 (WGS84 の地点・視差) と月の位相は `horizon::sky` と同じ関数 (`horizon::phase_about`) 新しい Law `alice-ephemeris/sun-low-usno` (`law::SUN_LOW_USNO`、式の数 `sun_low::LAW_CONSTANTS` の bit と、時刻系・`moon98`・GMST・IAU 2006 の Law の識別子を畳む、基準の格子は 1972–2099 の 240 時刻 × 6 地点) 試験: `tests/oracle_sun_low.rs` (`horizon::sky_at_unix_ms` と 1960–2100 の 1500 時刻 × 6 地点で比べ、太陽 0.025°・地平より上の月 0.01°・輝面比は両者の和の半分 (rad) 以内、比較件数 0 は fail、最大値を出力する、USNO の式を D = 0 と 1 で独立に計算した値と照合、κ がちょうど足されている、距離の式) 範囲の導出は USNO の誤差 0.0167° + 章動の省略 0.0032° + GMST 0.0018° = 0.0217°
- `time`: `CivilDate::from_ymd` (年・月・日を検査して作る、月が 1..=12 の外・月の日数を超える日 (2 月 29 日は閏年だけ)・年が ±10⁹ の外は `TimeError::InvalidDate`) と `CivilDate::days_until` (2 つの日付の修正ユリウス日の差、整数の日数) 試験は `tests/civil_date_from_ymd.rs` (Fliegel–Van Flandern のユリウス日の式との 2 万組、1970-01-01 から 2000-01-01 が 10957 日、400 年で 146 097 日、`Timestamp::plus_days` との一致、範囲の両端)
- `time`: `Timestamp::checked_plus_days` / `checked_plus_seconds` (範囲を出ると `None`) と `plus_seconds` (範囲の端で止まる) 試験は `tests/time_millis_and_local_date.rs` (範囲の最後の秒、i64 の両端、9600 万日)
- `time`: `Timestamp::rfc3339_millis_z` (RFC 3339 の `Z`、端数は常に 3 桁で ms より下は切り捨て、`2023-11-14T22:13:20.000Z`)、`Timestamp::civil_date_at_offset` (UTC から東へ秒数の時差での暦の日付、1 日以上の時差は `None`) と `CivilDate` (`Display` は `YYYY-MM-DD`)、時差の出所の trait `UtcOffsetAt` (closure が実装する、瞬間ごとに時差を返すので夏時間の前後が別の時差になる) と `Timestamp::civil_date_in` 新しい optional feature `os-local` で `OsLocalZone` (OS の地域の時間帯、その瞬間の時差を読む) OS を呼ぶ部分は新しい workspace member `os-local/` (`alice-ephemeris-os-local`、unix は `localtime_r` の `tm_gmtoff`、Windows は `SystemTimeToTzSpecificLocalTimeEx`) に分け、この crate は `unsafe` を禁止したまま `from_system_time` の文書に分解能は platform の `SystemTime` のもの (Windows 100 ns、unix 1 ns か 1 µs) と書いた 試験: `tests/time_millis_and_local_date.rs` (固定の時刻の 3 桁の形と読み戻し、時差ごとの日付、1 日以上の時差、夏時間の前後で時差を変える zone、`os-local` で `TZ` を変えた OS の zone)、`os-local/tests/offsets.rs` (unix は `TZ` で選んだ zone を IANA の値と 14 件で照合、New York の 2026 年の夏時間の両端と 1969 年の London を含む、Windows は名前で選んだ Eastern Standard Time を同じ値と照合し、地域の zone を .NET の `TimeZoneInfo.Local` の読みと照合、OS が持てない瞬間は `None`) CI の test job (5 OS) に os-local の試験と clippy、clippy job に feature `os-local` の clippy を足し、`scripts/preflight.sh` を作り直した
- `time` module: `Timestamp` (POSIX time、1970-01-01T00:00:00Z からの i64 秒 + ns、範囲は −262143 年から 262142 年) unix の秒と ms は切り捨て (`from_unix_millis` / `unix_millis` / `unix_seconds`)、`plus_days` は範囲の端で止まる、`whole_seconds_since` / `whole_days_since` は 0 方向に丸める 文字の形は RFC 3339 の `Z` (`rfc3339_z`) と `+00:00` (`rfc3339`)、`YYYY-MM-DD HH:MM:SS UTC` (`Display`)、`YYYYMMDDTHHMMSSZ` (`compact`) で、端数は ns を保つ 0 / 3 / 6 / 9 桁の最短 `parse_rfc3339` / `FromStr` は `Z` / `z` / `UTC` / `±HH:MM` を読み、存在しない日付・秒 60・範囲外を断る 暦は `calendar` の `civil_from_mjd` / `mjd_from_civil` を使い、全部 `core` で割り当てなし `std` で `from_system_time` (この crate は時計を読まない)、新しい optional feature `serde` で `Z` の文字列として serialize / deserialize 試験: `tests/unix_time_forms.rs` (固定の時刻の文字の形・読める形と断る形・ms と秒の切り捨て・範囲の端・日数の加算・秒差と日数差、期待値は広く使われている Rust の日時の library の出力を literal にしたもの) と module の単体試験
- sky module: `stars_table_written_brightest(n)` が `sky/stars_bright.bin` (`sky/stars.bin` の明るい方から n 星、同じ列ごとの配置で各列 n 個、n × 14 byte) を受け取る 1 ≦ n < `stars_len` だけを受け取り、その n 星の出力は全体の表と bit で同じ、残りは NaN 全体の表は `stars_table_written` のまま (全体の出力の digest は不変) 明るい星の表は全体の表として受け取らない page は全体の表が届く前に明るい星だけ描ける `sky/stars_bright.bin` は等級 3.5 以下の 287 星 (4,018 byte、brotli 2,834 byte)、`scripts/gen_star_bright.py` が `sky/stars.bin` から書く 試験: `sky/tests/bright.rs` (24 入力で bit 一致、範囲外の n を拒否、0 で埋めた上に書いて全体の表の残りに頼らない)、`scripts/test_gen_star_table.py` (先頭 n 列 = 先頭 n 行の `binary`、commit した file が生成と同じ)、`scripts/run_sky_wasm.mjs` (wasm でも同じ bit、export の一覧に追加)

### Changed
- CI: 公開文の検査 (`scripts/public_text.sh` / `.github/workflows/public-text.yml` / `scripts/test_public_text.py`) を ALICE-Audit の版にそろえ、検査器の pin を ALICE-Law a5824065 に上げた 枝の最初の push はその push が新しく公開する commit だけを読む
- CI: 公開文の検査 (`.github/workflows/public-text.yml` / `scripts/public_text.sh` / `scripts/test_public_text.py`) を ALICE-Law の計画どおりの中身に移し、`.github/public-text-pin` を検査器の rev a5824065 (sha256 8ee97437…) に上げる 検査は merge commit と `--new-since` の範囲を読む
- CI: 共有の `.github/workflows/eol.yml` と `scripts/test_check_eol.py` を他の ALICE crate と同じ中身にした (action の pin を checkout v7.0.1 / setup-python v7.0.0 に、試験の git は system と global の設定を読まず branch を main で作る)
- browser build: `det_math_semantics_id` (alice-det-math 全体の識別子の pointer) を外し、`law_count` と `law_semantics_id(i)` (`law::ALL` の i 番目の Law の識別子、範囲外は null) を export する node の runner は 12 本の Law の識別子を log に出し、件数 0 か範囲外が null でなければ fail 各 Law の識別子は呼ぶ関数の識別子を畳むので、どの算術で計算したかは Law の識別子で分かる `alice-det-math` は `#[path]` で取り込む `tests/law_ids.rs` が使い、`src/lib.rs` に `use alice_det_math as _;` と理由を書いて依存を見える形にした
- CI: wasm32 の job の wasmtime を v49.0.2 に固定し、配布物を SHA-256 (a4d6e9e3…、release の digest と手元の再計算で一致) で照合して retry 付きで取り、binary を cache する 配布元が落ち続けた時は同じ版の wasmtime-cli を crates.io から `cargo install --locked` で作る `wasmtime --version` が動かなければ fail (setup action は latest を選び、配布元の HTTP 504 で他の repository の job が落ちた)

### Changed

- `sky/stars.bin` を 14 byte / 星にした (36 → 14、brotli 100,605 → 40,691 byte): 星表の値は全部決まった桁の小数 (赤経・赤緯は 1e-4 度、固有運動は 1e-3 秒角 / 年、等級は 0.01) なので、その桁の整数を列ごとに持つ (ra・dec は i32、pm_ra・pm_dec・mag は i16、little endian) 読み戻した値は `star_table::BRIGHTEST` の f64 / f32 と bit で一致し (全 5080 星を `tests/oracle_stars.rs` で照合)、sky module の星の出力の digest は不変 生成器は bit で一致しない値があると止まる `stars_table_written` が受け取る大きさは `stars_len` × 14
- Law 識別子 8 本 (`tdb-spice-et` / `tdb-fb1990` / `julian-date` / `teme-itrs-gmst82` / `iau2006-2000a-cio` / `earth-epv00` / `moon98` / `sun-moon-horizon`) は `alice-det-math` 全体の識別子でなく、この crate が呼ぶ 8 関数の識別子 (`law::DET_MATH_FUNCTIONS` / `DET_MATH_PINS`) を畳む 基準の格子の出力の digest は全部不変 前の値は `law::PREVIOUS_SEMANTICS_IDS` に残し、`law::names_law` が両方を読む 呼ばない関数が動いても識別子は動かず、呼ぶ関数が動けば compile が止まる `alice-det-math` は rev から `branch = "main"` + version 0.6 に

### Added
- CI: 他の crate の `PREVIOUS_*_SEMANTICS_IDS` は一覧全体としてだけ使える (`contains` / `len` / `is_empty`、全体を回す iterator や for、引数として丸ごと渡す) とし、添字・slice のパターン・`.first` / `next` / `take` などを拒む `scripts/upstream_previous_ids_check.py` と試験を足した (ALICE-Edge と同じ中身の共有 file) 上流は major で一覧を空にする 走査した .rs が 0 件なら失敗 (ci.yml と preflight)
- CI と preflight: 共有の `scripts/lock_sources_check.py` と試験 (ALICE-Edge と同じ bytes) を持つ 追跡している全ての Cargo.lock が alice-* を git から取り、lock の間で同じ source を引くかを見る (fuzz / tools の lock だけが古い commit に残るのを止める、lock が 1 本も読めなければ失敗)

- `star_table`: Bright Star Catalog の等級 6.0 までの 5080 星 (`BRIGHTEST`、`STAR_COUNT`) と `stars`: 地平座標への変換
- sky module: `moon_alt_az_lit`、`stars_alt_az_mag` 表は持たず、page が `sky/stars.bin` を `stars_table` に書いて `stars_table_written` で渡す (表が無ければ NaN)

### Changed

- sky module: Moon の級数の範囲外の日付と 2^63 以上の時刻は NaN を返す

### Fixed

- sky module: build 機に rust-src があるかで bytes が変わっていた (標準ライブラリの path の名前が違う) どちらでも `/rustc/<commit>` にそろえ、sysroot の写しの path は path scan で fail にする

### Changed

- **Breaking:** 破壊的変更: `sunmoon::moon98` は `Pv` でなく `MoonPv { geocentric, in_range }` を返す `in_range` は日付が ERFA の精度の範囲 (ERFA の注 3 の ELP/MPP02 との比較の 1950–2100、J2000.0 から T が −0.5 から +1.0 Julian 世紀) にあるか (ERFA の routine は状態を返さない) 位置と速度の値と `law::MOON98` の識別子は変わらない
- `alice-det-math` を git rev `6384856c` (0.5.2) で引く
- manifest の authors から address を外した

### Added

- CI の browser job: `scripts/sky_wasm_repro.sh` が `sky/` を深さの違う 2 つの dir で build して同じ bytes であること、`scripts/wasm_path_scan.py` が build path (home・temp・cargo home) を含まないことを確かめる (hit と 0 module は失敗、試験 `scripts/test_wasm_path_scan.py`) root を workspace (`.`, `browser`, `sky`、default-members は `.`) にした: workspace の外の package は Cargo の metadata が絶対 path から作られ、同じ source が dir ごとに違う bytes になっていた `browser/` と `sky/` の lock は root の 1 つに統合
- `horizon::sky_at_unix_ms(unix_ms, &site)`: Unix ミリ秒 (browser の時計) で表した UTC の時刻の空 TT は UTC の表記から閏秒の表を通して作り (表の期限を過ぎたら新しい閏秒は無いとみなす)、UT1 は UTC とし (|UT1 − UTC| < 0.9 s、空の回転で ≤ 14″)、極の座標は 0 UTC の始まり (1960) より前は `TimeError::BeforeUtc` 試験 `tests/horizon_unix.rs` (2026 年 3 月の分点で太陽直下点の高度 > 89° と対蹠点 < −89°、2026 年の TT − UTC = 37 s + 32.184 s を外から与えた `horizon::sky` と 1e-11 rad 以内、1960 より前は誤り) 変異 4 本 (UT1 に TT / 閏秒なし / 月と日の入替 / ミリ秒落ち) はそれぞれ red
- `sky/` (crate `alice-ephemeris-sky`、wasm32-unknown-unknown の cdylib): web page が読む module で export は `sun_alt_az(unix_ms, latitude_deg, longitude_deg)` だけ (Law の検査は `browser/` に残る) page が `Date.now()` と度で呼び、返した pointer に太陽の高度と方位 (radian) を 2 つの `f64` で書く 整数でないミリ秒・1960 より前・地球上にない場所 (有限でない、|緯度| > 90、|経度| > 180) は NaN release (profile sky: lto、opt-level z、panic abort、build path を remap し symbol を除く) で約 155 KB 試験: `sky/tests/native.rs` (`sky/expected.txt` の 24 入力 (1972〜2096、両極・日付変更線を含む) の出力の sha256 を固定、不正な入力で NaN、分点の太陽直下点で > 89°)、`scripts/run_sky_wasm.sh` が wasm を node で同じ file に対して実行し同じ sha256、export が `memory` と `sun_alt_az` だけ、分点の太陽直下点で 89.981° と対蹠点で −89.981° を確かめる (CI の browser job) `tests/law_ids_sunmoon.rs` の `unix_sky_digest` (1972〜2099 の 12 時刻 × 5 地点) は native と browser の両方で `sky_at_unix_ms` を固定する
- CI の `browser` job: `tests/law_ids*.rs` の Law 識別子の検査と bench の太陽と月の出力の digest (11 本) を
  wasm32-unknown-unknown (web page が読む target) で build し node で実行する
  (`browser/`、`scripts/run_browser_wasm.sh`) 1 本でも trap する / 0 本 / 本数が
  `#[test]` の数と違う時は red `horizon::sky` の 1 回の時間・build の大きさ・使った
  alice-det-math の `SEMANTICS_ID` を出す (報告のみ) 検査の本体は test file の `*_check` 関数で、`#[test]` はそれを呼ぶ
- 3 つの test file (`tests/law_ids*.rs`) の SHA-256 の helper (`hex` / `digest` / `law_id`) を `browser/src/law_digest.rs`
  の 1 か所にした (これまで 3 file に同じ写し) native の試験は dev-dependency の `alice-ephemeris-browser`
  から、browser の build は自分の crate から同じ code を使う 太陽と月の bench の入力の出力の digest
  (`bench_sky_digest`、2000 点) を native と browser の両方で同じ値に照合する
  ⚠️ この digest と Law 識別子は alice-det-math の世代 (今は rev 6384856c、SEMANTICS_ID 85e08846…) の値で、
  det-math の世代を揃える変更 (Physics・SDF は rev 2d01c63f) の時にその変更と一緒に動く
- `scripts/machete_metadata_check.py` (CI の unused-deps job と preflight): どの Cargo.toml にも
  cargo-machete の ignore の指定を置かない 各 manifest を TOML として読み (table / dotted key /
  inline table / quoted key のどの書き方も同じ key になる)、`package.metadata` か
  `workspace.metadata` に `cargo-machete` があれば red、読めない manifest と manifest 0 件も red
  使い道が machete に見えない依存は、見える形にする
- `bench_sky_digest` は loop の回数でなく hash した byte 数 (`Hasher::len`) を照合する
- `Instant<S>` on the `Tai`, `Tt` and `Tdb` scales: `i64` seconds since
  J2000.0 plus attoseconds, checked integer arithmetic, `Duration`.
- UTC ↔ TAI (`UtcDateTime::to_tai`, `UtcDateTime::from_tai`,
  `tai_minus_utc`): the TAI − UTC table from 1960-01-01 (1960–1971 drift
  expressions in exact rationals, leap seconds through 2017-01-01, 23:59:60),
  valid until the table's expiry 2027-06-28; `ExpiryPolicy` and
  `Provenance` for dates past it.
- TAI ↔ TT (TT = TAI + 32.184 s).
- TT ↔ TDB with two models, `TdbModel::SpiceEt` and `TdbModel::Fb1990`;
  Fb1990 is defined within ±110,000 Julian years of J2000 TT
  (`tdb::FB1990_DOMAIN_MILLENNIA`) and returns NaN /
  `TimeError::OutOfRange` outside without evaluating the series. Inside it
  |TDB − TT| ≤ 0.920 s is proven from the coefficients (each sine at most 1,
  plus the f64 rounding bound), checked by a test; that bound reaches 1 s
  before 115,000 years, so a wider domain such as 120,000 years (where
  ERFA's value is still below 1 s) cannot be proven this way and is not used.
  The domain is part of the `TDB_FB1990` Law: its data and its reference
  grid (which includes both ends of the domain, half a second inside, and
  half a second and one second beyond).
  No earlier identifier was released, so no old → new entry is listed.
- Two-part Julian Date (`Jd2`) and exact Modified Julian Date (`Mjd`).
- `eop`: `EopRow::parse_finals2000a` reads IERS Rapid Service `finals2000A`
  rows (Bulletin A columns) as the integers they print; `EopTable::at` gives
  UT1 − TAI, the pole coordinates and dX, dY by 4-point Lagrange in the TAI
  time of the rows, with observed / predicted flags and the leap-table
  provenance; `Instant<Tai>::to_ut1` and `Instant<Ut1>::to_tai` (scale
  `Ut1`); `TimeError::EopOutOfRange` outside the rows.
- `frames`: Earth rotation angle (`era00`, `Instant<Ut1>::earth_rotation_angle`),
  GMST 1982 (`gmst82`), s′ (`sp00`), polar motion (`pom00`), TEME → ITRS
  (`TemeToItrs`), IAU 2006/2000A precession-nutation (`nut00a`, `nut06a`,
  `pfw06`, `obl06`, `pnm06a`), the CIO locator (`s06`) and the CIO-based
  matrices (`c2ixys`, `c2i06a`, `c2tcio`, `c2t06a`), in ERFA's operation order
  with alice-det-math's transcendentals.
- Laws `ut1-tai-eop`, `era-2000`, `teme-itrs-gmst82` and `iau2006-2000a-cio`
  in `law::ALL`.
- `sunmoon`: the Earth's heliocentric and barycentric position and velocity
  (`epv00`, ERFA `eraEpv00`, simplified VSOP2000) with the geocentric Sun
  (`EarthPv::sun_geocentric`), and the Moon's geocentric position and velocity
  (`moon98`, ERFA `eraMoon98`, Meeus 1998 rotated into the GCRS), in ERFA's
  operation order with alice-det-math's sines and cosines. ERFA's own
  departures are kept: the Moon's mean longitude omits the light-time
  correction (0.744″ from Meeus), its velocity neglects the spin of the
  precessing ecliptic (≤ 3 mm/s), and the rate of Meeus's argument A₁ is
  taken as 0.003958°/century (≤ 2.2 mm/s). Laws `earth-epv00` and `moon98` in
  `law::ALL`. Checked against ERFA's expressions in IEEE binary64 (bounds
  derived per row), pyerfa, JPL Horizons DE441 and Meeus Example 47.a.
- `horizon`: the Sun and the Moon in a site's sky (`sky`): geometric
  topocentric altitude, azimuth and distance on the WGS84 ellipsoid (`Site`,
  `Site::itrs` as ERFA `eraGd2gce`) through `frames::c2t06a` with the caller's
  UT1 and pole coordinates, so the Moon's parallax is included; the Moon's
  geocentric phase angle, illuminated fraction and waxing (`moon_phase`). No
  light time, aberration or refraction. Law `sun-moon-horizon` in `law::ALL`
  (its data holds the identifiers of `earth-epv00`, `moon98` and
  `iau2006-2000a-cio`). Checked against JPL Horizons observer tables at four
  sites, reached through UTC → TAI → TT and the IERS rows of the EOP excerpt.
- Laws with semantics identifiers (`law::ALL`).
- Reference tables generated from ERFA and CSPICE (`scripts/gen_time_golden.py`)
  and golden output digests checked on every CI platform and wasm32. The
  ERFA float columns are its expressions evaluated in IEEE binary64 with
  correctly rounded sines (a compiled ERFA may fuse a·b + c), so every table
  is reproduced bit for bit on arm64 and x86_64; pyerfa agrees within a
  derived bound.
- `scripts/mutants-equivalent.txt` with `scripts/mutants_equivalent_check.py`:
  the surviving mutants that cannot change a result, each with its reason;
  the check fails on an unlisted survivor, on a listed entry that no longer
  survives, and on an empty list, and reports timeouts as unverified.
- `scripts/public_text.sh`: the public text check on every tracked file and on
  the commits since the previous head; with no previous head (the first
  commit range of a branch) it reads the whole history, the first commit
  included.
