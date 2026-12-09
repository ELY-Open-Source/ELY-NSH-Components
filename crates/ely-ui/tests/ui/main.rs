//! The `ely/ui` set run headless: a module per component, plus themes and conventions.

mod address_form;
mod alert;
mod anchor;
mod aspect_ratio;
mod avatar;
mod avatar_group;
mod back_button;
mod badge;
mod barcode;
mod blockquote;
mod breadcrumb;
mod button;
mod button_group;
mod caption;
mod card;
mod cascader;
mod checkbox;
mod checkbox_group;
mod chip_select;
mod code;
mod code_block;
mod color_swatch_picker;
mod combobox;
mod consent_form;
mod conventions;
mod copy_button;
mod counter;
mod data_table;
mod dialog;
mod divider;
mod dynamic_field_list;
mod empty_state;
mod fader;
mod field_set;
mod filter_bar;
mod filter_panel;
mod form;
mod form_field;
mod form_section;
mod form_wizard;
mod frame;
mod heading;
mod highlight;
mod hold_button;
mod icon;
mod icon_button;
mod icon_picker;
mod image;
mod indicator;
mod inline_edit;
mod input_affix;
mod kbd;
mod key_cap;
mod key_value_editor;
mod knob;
mod label;
mod led_indicator;
mod link;
mod list_box;
mod loading_button;
mod login_form;
mod logo;
mod masked_input;
mod menu_item;
mod mono_readout;
mod multi_select;
mod nav_item;
mod number_display;
mod number_field;
mod open_orders_table;
mod oscilloscope;
mod otp_input;
mod page_dots;
mod pagination;
mod panel;
mod password_field;
mod payment_card_form;
mod position_close_dialog;
mod power_toggle;
mod progress_bar;
mod progress_ring;
mod qr_code;
mod query_builder;
mod radio_group;
mod rating;
mod relative_time;
mod rocker_switch;
mod scroll_area;
mod scrubbable_number;
mod search_bar;
mod search_field;
mod segmented_control;
mod select;
mod signature_pad;
mod signup_form;
mod skeleton;
mod skip_link;
mod slider;
mod sort_menu;
mod spacer;
mod spinner;
mod split_button;
mod stack;
mod status_dot;
mod step_indicator;
mod survey_question;
mod switch;
mod tab;
mod tag;
mod tag_input;
mod text;
mod text_area;
mod text_field;
mod theme;
mod thumbnail;
mod toast;
mod toggle_button;
mod toggle_chip;
mod tooltip;
mod trading_hotkey_bar;
mod transfer_list;
mod tree_select;
mod tri_state_checkbox;
mod truncate;
mod validation_summary;
mod video_frame;

use std::sync::{Arc, Mutex};

use nsh_core::{MountBatch, MountItem, NodeId, Size, element::{Component, Root}, prelude::*, time::Clock};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

/// The mount items an app sent.
type Seen = Arc<Mutex<Vec<MountItem>>>;

/// `C` rendered headless on a phone-sized surface in the orthographic theme, its mount items recorded.
fn start<C: Component>() -> (Headless, Seen)
where
    C::Props: Default,
{
    start_on::<C>(Clock::system())
}

/// [`start`] on `clock`: a manual one moves only as the test says.
fn start_on<C: Component>(clock: Clock) -> (Headless, Seen)
where
    C::Props: Default,
{
    let root = Root::of::<C>().tokens(ely_base::theme::tokens("orthographic").unwrap());
    let config = EngineConfig { viewport: Size::new(px(390.0), px(844.0)), clock, ..EngineConfig::new(root) };
    let mut app = Headless::start(config).unwrap();
    let seen = Seen::default();
    let log = seen.clone();
    app.observe(move |_: &str, batch: &MountBatch| log.lock().unwrap().extend(batch.items.iter().cloned()));
    app.first_render().unwrap();
    assert!(app.settle(), "the app never settled");
    (app, seen)
}

/// The last frame the platforms got for view `id`.
fn frame(seen: &Seen, id: NodeId) -> Bounds<Points> {
    seen.lock().unwrap().iter().rev().find_map(|item| match item {
        MountItem::Frame { id: of, frame } if *of == id => Some(*frame),
        _ => None,
    }).unwrap()
}
