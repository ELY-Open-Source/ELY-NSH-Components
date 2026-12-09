//! The `ely/ui` set run headless: a module per component, plus themes and conventions.

mod action_sheet;
mod address_form;
mod agenda_view;
mod alert;
mod alert_dialog;
mod anchor;
mod app_switcher;
mod aspect_ratio;
mod avatar;
mod avatar_group;
mod back_button;
mod badge;
mod banner;
mod bar_chart;
mod barcode;
mod blockquote;
mod box_plot;
mod breadcrumb;
mod button;
mod button_group;
mod calendar;
mod callout;
mod candlestick_chart;
mod caption;
mod card;
mod card_grid;
mod cascader;
mod chart_legend;
mod chart_tooltip;
mod checkbox;
mod checkbox_group;
mod chip_select;
mod coachmark;
mod code;
mod code_block;
mod color_swatch_picker;
mod combobox;
mod command_palette;
mod comparison;
mod consent_form;
mod conventions;
mod copy_button;
mod countdown;
mod counter;
mod data_table;
mod date_picker;
mod description_list;
mod dialog;
mod diff_viewer;
mod divider;
mod drawer;
mod dropdown_menu;
mod dynamic_field_list;
mod editable_table;
mod empty_state;
mod fader;
mod feed;
mod field_set;
mod filter_bar;
mod filter_panel;
mod form;
mod form_field;
mod form_section;
mod form_wizard;
mod frame;
mod fullscreen_modal;
mod funnel_chart;
mod gantt_chart;
mod gauge_chart;
mod hamburger_menu;
mod heading;
mod heatmap;
mod highlight;
mod hold_button;
mod hover_card;
mod icon;
mod icon_button;
mod icon_picker;
mod image;
mod indicator;
mod inline_confirm;
mod inline_edit;
mod input_affix;
mod json_viewer;
mod kanban;
mod kbd;
mod key_cap;
mod key_value_editor;
mod knob;
mod kpi_strip;
mod label;
mod led_indicator;
mod lightbox;
mod line_chart;
mod link;
mod list;
mod list_box;
mod loading_button;
mod log_viewer;
mod login_form;
mod logo;
mod masked_input;
mod mega_menu;
mod menu;
mod menu_bar;
mod menu_item;
mod mono_readout;
mod month_picker;
mod multi_select;
mod nav_bar;
mod nav_item;
mod navigation_rail;
mod notification;
mod notification_center;
mod number_display;
mod number_field;
mod open_orders_table;
mod oscilloscope;
mod otp_input;
mod overlay;
mod page_dots;
mod pagination;
mod panel;
mod password_field;
mod payment_card_form;
mod pie_chart;
mod pivot_table;
mod popover;
mod position_close_dialog;
mod power_toggle;
mod progress_bar;
mod progress_ring;
mod property_grid;
mod qr_code;
mod query_builder;
mod radar_chart;
mod radio_group;
mod rating;
mod relative_time;
mod rocker_switch;
mod sankey_chart;
mod scatter_chart;
mod scroll_area;
mod scrubbable_number;
mod search_bar;
mod search_field;
mod segmented_control;
mod segmented_nav;
mod select;
mod side_bar;
mod signature_pad;
mod signup_form;
mod skeleton;
mod skip_link;
mod slider;
mod sort_menu;
mod spacer;
mod sparkline;
mod spinner;
mod split_button;
mod spotlight;
mod stack;
mod stat_card;
mod status_dot;
mod step_indicator;
mod steps_nav;
mod survey_question;
mod switch;
mod tab;
mod tab_bar;
mod table_of_contents;
mod tabs;
mod tag;
mod tag_input;
mod text;
mod text_area;
mod text_field;
mod theme;
mod thumbnail;
mod time_picker;
mod timeline;
mod timezone_picker;
mod toast;
mod toggle_button;
mod toggle_chip;
mod toolbar;
mod tooltip;
mod tour;
mod trading_hotkey_bar;
mod transfer_list;
mod tree_select;
mod tree_table;
mod treemap;
mod tri_state_checkbox;
mod truncate;
mod validation_summary;
mod video_frame;
mod week_view;
mod audio_player;
mod video_player;
mod mini_player;
mod playlist;
mod carousel;
mod image_gallery;
mod image_cropper;
mod image_compare;
mod volume_control;
mod playback_speed;
mod subtitle_track;
mod scrubber;
mod media_controls;
mod camera_capture;
mod file_upload;
mod dropzone;
mod file_list;
mod file_card;
mod upload_progress;
mod file_browser;
mod file_preview;
mod pdf_viewer;
mod image_uploader;
mod attachment_bar;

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
mod rich_text_editor;
mod markdown_editor;
mod code_editor;
mod mention_input;
mod color_picker;
mod curve_editor;
mod formula_input;
mod slash_menu;
mod find_replace;
mod whiteboard_canvas;
mod node_editor;
mod spreadsheet_grid;
mod terminal_view;
mod emoji_picker;
mod chat_thread;
mod message_bubble;
mod composer;
mod conversation_list;
mod typing_indicator;
mod comment_thread;
mod reaction_bar;
mod presence_avatars;
mod share_sheet;
mod invite_dialog;
mod activity_log;
mod call_controls;
mod video_grid;
mod user_card;
mod window_title_bar;
mod window_controls;
mod status_bar;
mod split_pane;
mod dock_layout;
mod tabbed_document;
mod inspector;
mod tray_menu;
mod keyboard_shortcut_help;
mod preferences_window;
