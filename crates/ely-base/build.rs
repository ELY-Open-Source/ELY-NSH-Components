//! Reads `ELY_SCALE`, the factor every size token is built at (1 to 3, 1 when unset or empty), into `OUT_DIR/scale.rs`.

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-env-changed=ELY_SCALE");
    let raw = env::var("ELY_SCALE").unwrap_or_default();
    let raw = raw.trim();
    let scale: f32 = if raw.is_empty() {
        1.0
    } else {
        match raw.parse::<f32>() {
            Ok(v) if v.is_finite() && (1.0..=3.0).contains(&v) => v,
            // Below 1 the touch targets fall under 44 pt (R10).
            _ => panic!("ELY_SCALE must be a number from 1 to 3 (got `{raw}`); leave it unset for 1"),
        }
    };
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("scale.rs");
    fs::write(out, format!("{scale:?}_f32")).expect("write OUT_DIR/scale.rs");
}
