//! The style layer: appearance on top of the headless layer.

pub mod adapt;
pub mod alert;
pub mod aspect_ratio;
pub mod avatar;
pub mod avatar_group;
pub mod badge;
pub mod barcode;
pub mod button;
pub mod button_group;
pub mod card;
pub mod cascader;
pub mod checkbox;
pub mod checkbox_group;
pub mod chip_select;
pub mod code;
pub mod code_block;
pub mod combobox;
pub mod container;
pub mod copy_button;
pub mod counter;
pub mod data_table;
pub mod dialog;
pub mod empty_state;
pub mod fader;
pub mod glyph;
pub mod grid;
pub mod highlight;
pub mod hold_button;
pub mod icon;
pub mod icon_button;
pub mod image;
pub mod indicator;
pub mod inline_edit;
pub mod knob;
pub mod link;
pub mod list_box;
pub mod logo;
pub mod masked_input;
pub mod number_display;
pub mod number_field;
pub mod omarchy;
pub mod oscilloscope;
pub mod otp_input;
pub mod progress;
pub mod radio_group;
pub mod rating;
pub mod relative_time;
pub mod safe_area;
pub mod scroll_area;
pub mod scrubbable_number;
pub mod segment;
pub mod segmented_control;
pub mod select;
pub mod skeleton;
pub mod slider;
pub mod spacer;
pub mod spinner;
pub mod split_button;
pub mod stack;
pub mod status_dot;
pub mod swatch_picker;
pub mod switch;
pub mod tag;
pub mod tag_input;
pub mod text;
pub mod text_area;
pub mod text_field;
pub mod themes;
pub mod toast;
pub mod toggle_button;
pub mod tokens;
pub mod tooltip;
pub mod transfer_list;
pub mod tree_select;
pub mod typography;
pub mod video_frame;

use nsh_core::prelude::*;

/// The appearance's half of `color`, for drawings; reading it follows light and dark.
pub fn resolve(color: AdaptiveColor) -> Hsla {
    if dark() { color.dark } else { color.light }
}
