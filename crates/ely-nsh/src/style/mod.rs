//! The style layer: appearance on top of the headless layer.

pub mod adapt;
pub mod button;
pub mod button_group;
pub mod copy_button;
pub mod data_table;
pub mod dialog;
pub mod fader;
pub mod glyph;
pub mod hold_button;
pub mod icon_button;
pub mod knob;
pub mod omarchy;
pub mod oscilloscope;
pub mod segment;
pub mod split_button;
pub mod themes;
pub mod toggle_button;
pub mod tokens;
pub mod typography;

use nsh_core::prelude::*;

/// The appearance's half of `color`, for drawings; reading it follows light and dark.
pub fn resolve(color: AdaptiveColor) -> Hsla {
    if dark() { color.dark } else { color.light }
}
