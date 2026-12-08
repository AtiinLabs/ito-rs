//! Host wall-clock time for expiry and filtering, never for ordering guarantees.
//!
//! Native tests which call these functions must supply `ito_clock_now_v1() -> i64`,
//! the native link name of the host import. No local clock substitutes for the host.
/// Returns UTC Unix milliseconds. Host failure cannot panic this wrapper.
#[must_use]
pub fn now_ms() -> i64 {
    // SAFETY: this nullary host import does not access guest memory.
    unsafe { crate::host::clock::now_v1() }
}
/// Returns UTC Unix seconds, rounding milliseconds toward negative infinity.
#[must_use]
pub fn now_secs() -> i64 {
    now_ms().div_euclid(1000)
}
