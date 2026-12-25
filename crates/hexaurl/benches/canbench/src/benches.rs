extern crate test;

use super::*;
use canbench_rs::bench;
use hexaurl::encode;
use once_cell::sync::Lazy;
use test::black_box;

const INPUT: &str = "hello-world";
const ENCODE_HYPHENS_OK: &str = "ab-cd-ef-gh";
const ENCODE_ERROR_CONSEC_HYPHEN: &str = "ab--cd-ef-gh";
const VALIDATE_SHORT_OK: &str = "abc";
const VALIDATE_MEDIUM_OK: &str = "hello-world-12";
const VALIDATE_LONG_OK: &str = "abcd-efgh-ijkl-mnop";
const VALIDATE_DELIM_HEAVY_OK: &str = "a-b-c-d-e-f-g-h-i-j-k";
const VALIDATE_ERROR_INVALID_CHAR: &str = "hello*world";
const VALIDATE_ERROR_CONSEC_HYPHEN: &str = "ab--cd-ef-gh";
static INPUT_ENCODED: Lazy<HexaUrl> = Lazy::new(|| HexaUrl::new(black_box(INPUT)).unwrap());
static FIRST_100_KEYS: Lazy<Vec<String>> =
    Lazy::new(|| MAP_KEYS.iter().take(100).map(|k| k.to_string()).collect());
static FIRST_100_HEX: Lazy<Vec<HexaUrl>> = Lazy::new(|| {
    FIRST_100_KEYS
        .iter()
        .map(|k| HexaUrl::new(k).unwrap())
        .collect()
});
#[bench]
fn bench_encode() {
    let res = HexaUrl::new(black_box(INPUT)).unwrap();
    black_box(res);
}

#[bench]
fn bench_encode_unchecked() {
    unsafe {
        let res = HexaUrl::new_unchecked(black_box(INPUT));
        black_box(res);
    }
}

#[bench]
fn bench_encode_hyphens_ok() {
    let res = encode::<16>(black_box(ENCODE_HYPHENS_OK));
    let _ = black_box(res);
}

#[bench]
fn bench_encode_error_consecutive_hyphen() {
    let res = encode::<16>(black_box(ENCODE_ERROR_CONSEC_HYPHEN));
    let _ = black_box(res);
}

#[bench]
fn bench_decode() {
    let res = black_box(INPUT_ENCODED.to_string());
    black_box(res);
}

#[bench]
fn bench_get_actor_by_hex() {
    FIRST_100_HEX.iter().for_each(|k| {
        let res = black_box(get_actor_by_hex(black_box(*k)));
        black_box(res);
    });
}

#[bench]
fn bench_get_actor_by_hex_string() {
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(get_actor_by_hex_string(black_box(k)));
        black_box(res);
    });
}

#[bench]
fn bench_get_actor_by_plain_string() {
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(get_actor_by_plain_string(black_box(k)));
        black_box(res);
    });
}

#[bench]
fn bench_get_actor_stable_by_hex() {
    FIRST_100_HEX.iter().for_each(|k| {
        let res = black_box(get_actor_stable_by_hex(black_box(*k)));
        black_box(res);
    });
}

#[bench]
fn bench_get_actor_stable_by_hex_string() {
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(get_actor_stable_by_hex_string(black_box(k)));
        black_box(res);
    });
}

#[bench]
fn bench_get_actor_stable_by_plain_string() {
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(get_actor_stable_by_plain_string(black_box(k)));
        black_box(res);
    });
}

#[bench]
fn bench_insert_actor_by_hex() {
    let actor = Principal::anonymous();
    FIRST_100_HEX.iter().for_each(|k| {
        let res = black_box(insert_actor_by_hex((black_box(*k), black_box(actor))));
        black_box(res);
    });
}

#[bench]
fn bench_insert_actor_by_hex_string() {
    let actor = Principal::anonymous();
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(insert_actor_by_hex_string((black_box(k), black_box(actor))));
        black_box(res);
    });
}

#[bench]
fn bench_insert_actor_by_plain_string() {
    let actor = Principal::anonymous();
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(insert_actor_by_plain_string((
            black_box(k),
            black_box(actor),
        )));
        black_box(res);
    });
}

#[bench]
fn bench_insert_actor_stable_by_hex() {
    let actor = Principal::anonymous();
    FIRST_100_HEX.iter().for_each(|k| {
        let res = black_box(insert_actor_stable_by_hex((
            black_box(*k),
            black_box(actor),
        )));
        black_box(res);
    });
}

#[bench]
fn bench_insert_actor_stable_by_hex_string() {
    let actor = Principal::anonymous();
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(insert_actor_stable_by_hex_string((
            black_box(k),
            black_box(actor),
        )));
        black_box(res);
    });
}

#[bench]
fn bench_insert_actor_stable_by_plain_string() {
    let actor = Principal::anonymous();
    FIRST_100_KEYS.iter().cloned().for_each(|k| {
        let res = black_box(insert_actor_stable_by_plain_string((
            black_box(k),
            black_box(actor),
        )));
        black_box(res);
    });
}

#[bench]
fn bench_validate_short_ok() {
    let res = validate::<16>(black_box(VALIDATE_SHORT_OK));
    let _ = black_box(res);
}

#[bench]
fn bench_validate_medium_ok() {
    let res = validate::<16>(black_box(VALIDATE_MEDIUM_OK));
    let _ = black_box(res);
}

#[bench]
fn bench_validate_long_ok() {
    let res = validate::<16>(black_box(VALIDATE_LONG_OK));
    let _ = black_box(res);
}

#[bench]
fn bench_validate_delim_heavy_ok() {
    let res = validate::<16>(black_box(VALIDATE_DELIM_HEAVY_OK));
    let _ = black_box(res);
}

#[bench]
fn bench_validate_error_invalid_char() {
    let res = validate::<16>(black_box(VALIDATE_ERROR_INVALID_CHAR));
    let _ = black_box(res);
}

#[bench]
fn bench_validate_error_consecutive_hyphen() {
    let res = validate::<16>(black_box(VALIDATE_ERROR_CONSEC_HYPHEN));
    let _ = black_box(res);
}
