//! A deterministic native host stub exercises the same import used by wasm.
use std::cell::Cell;
thread_local! { static NOW: Cell<i64> = const { Cell::new(0) }; }
#[unsafe(no_mangle)]
pub extern "C" fn ito_clock_now_v1() -> i64 {
    NOW.with(Cell::get)
}
#[test]
fn wrappers_preserve_milliseconds_and_floor_seconds_without_panics() {
    for (milliseconds, seconds) in [
        (0, 0),
        (999, 0),
        (1000, 1),
        (1234567890123, 1234567890),
        (-1, -1),
        (-1001, -2),
        (i64::MIN, i64::MIN.div_euclid(1000)),
        (i64::MAX, i64::MAX / 1000),
    ] {
        NOW.with(|now| now.set(milliseconds));
        assert_eq!(ito_rs::clock::now_ms(), milliseconds);
        assert_eq!(ito_rs::clock::now_secs(), seconds);
    }
}
