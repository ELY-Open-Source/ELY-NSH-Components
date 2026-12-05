//! The style layer: appearance on top of the headless layer.

pub mod adapt;
pub mod data_table;
pub mod dialog;
pub mod fader;
pub mod knob;
pub mod omarchy;
pub mod oscilloscope;
pub mod segment;
pub mod themes;
pub mod tokens;
pub mod typography;

use nsh_core::prelude::*;

/// The appearance's half of `color`, for drawings; reading it follows light and dark.
pub fn resolve(color: AdaptiveColor) -> Hsla {
    if dark() { color.dark } else { color.light }
}
