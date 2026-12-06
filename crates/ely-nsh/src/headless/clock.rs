//! Local wall time, as NSH's calendar reads today: chrono's local zone natively, the browser's offset on the web.

use chrono::NaiveDateTime;

/// Now in the local time zone.
pub fn local_now() -> NaiveDateTime {
    let ms = nsh_core::time::unix_ms();
    let utc = chrono::DateTime::from_timestamp_millis(ms as i64).unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::TimeZone;
        chrono::Local
            .from_utc_datetime(&utc.naive_utc())
            .naive_local()
    }
    #[cfg(target_arch = "wasm32")]
    {
        #[link(wasm_import_module = "nsh")]
        unsafe extern "C" {
            /// The offset of local time at `ms` in seconds east of UTC (`nsh.js` `localOffset`).
            fn local_offset(ms: f64) -> f64;
        }
        // SAFETY: a pure host function NSH's web host provides.
        let east = unsafe { local_offset(ms) };
        if !east.is_finite() {
            log::error!(target: "ely_nsh::clock", "the host gave no local offset; UTC stands in");
        }
        let east = if east.is_finite() { east as i64 } else { 0 };
        (utc + chrono::TimeDelta::try_seconds(east).unwrap_or_default()).naive_utc()
    }
}
