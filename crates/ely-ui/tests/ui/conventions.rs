//! Conventions every component follows: touch slop on touch idioms, reduce motion, events by id.

use std::sync::{Arc, Mutex};

use ely_base::{ButtonVariant, button, h_stack, motion};
use ely_finance::{HotkeyAction, trading_hotkey_bar};
use nsh_core::{EdgeInsets, MountBatch, MountItem, Size, element::Root, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Probe() -> impl IntoElement {
    let last = signal(SharedString::from("none"));
    let actions = vec![
        HotkeyAction { id: "buy".into(), label: "BUY".into(), key: "f1".into(), variant: ButtonVariant::Accent },
        HotkeyAction { id: "sell".into(), label: "SELL".into(), key: "f2".into(), variant: ButtonVariant::Primary },
    ];
    view()
        .child(button().label("tall"))
        .child(h_stack().child(button().label("i").size(ely_base::Size::Small)))
        .child(trading_hotkey_bar().actions(actions).on_action(move |id: &SharedString| last.set(id.clone())))
        .child(text(move || format!("last:{}", last.get())))
        .child(text(move || format!("fast:{}", motion::duration(80.0)())))
}

fn start() -> (Headless, Arc<Mutex<Vec<MountItem>>>) {
    let config = EngineConfig { viewport: Size::new(px(390.0), px(844.0)), ..EngineConfig::new(Root::of::<Probe>().tokens(ely_base::theme::tokens("orthographic").unwrap())) };
    let mut app = Headless::start(config).unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    app.observe(move |_: &str, batch: &MountBatch| log.lock().unwrap().extend(batch.items.iter().cloned()));
    app.first_render().unwrap();
    (app, seen)
}

#[test]
fn hotkey_bar_reports_the_pressed_action() {
    let (mut app, _) = start();
    app.press("SELL [F2]").unwrap();
    assert!(app.shows("last:sell"));
}

#[test]
fn reduce_motion_zeroes_durations() {
    let (mut app, _) = start();
    assert!(app.shows("fast:80"));
    app.set_environment("reduce motion", |e| e.reduce_motion = true).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("fast:0"));
}

/// The hit slop the platforms last got for the pressable view showing `label`.
fn slop(app: &Headless, seen: &Arc<Mutex<Vec<MountItem>>>, label: &str) -> EdgeInsets {
    let id = app.screen().press_target(label).unwrap().unwrap();
    seen.lock().unwrap().iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.hit_slop),
        _ => None,
    }).unwrap_or_default()
}

#[test]
fn touch_idiom_widens_a_40pt_button_to_44pt() {
    let (mut app, seen) = start();
    assert!(app.settle(), "the app never settled");
    let tall = slop(&app, &seen, "TALL");
    assert_eq!((tall.top, tall.bottom), (px(2.0), px(2.0)));
}

#[test]
fn touch_idiom_widens_a_narrow_button_to_44pt_both_ways() {
    let (mut app, seen) = start();
    assert!(app.settle(), "the app never settled");
    let id = app.screen().press_target("I").unwrap().unwrap();
    let size = seen.lock().unwrap().iter().rev().find_map(|item| match item {
        MountItem::Frame { id: of, frame } if *of == id => Some(frame.size),
        _ => None,
    }).unwrap();
    let slop = slop(&app, &seen, "I");
    assert!(size.width.0 < 44.0, "the probe button is not narrow: {size:?}");
    assert_eq!(size.width + slop.left + slop.right, px(44.0));
    assert_eq!(size.height + slop.top + slop.bottom, px(44.0));
}
