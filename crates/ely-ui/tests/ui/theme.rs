//! Theme switches and the system appearance restyle the tree without creating or removing views.

use std::sync::{Arc, Mutex};

use ely_base::{ButtonVariant, button, h_stack, theme};
use ely_finance::{HotkeyAction, trading_hotkey_bar};
use nsh_core::{MountBatch, MountItem, Size, element::Root, platform::ColorScheme, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

type Seen = Arc<Mutex<Vec<MountItem>>>;

#[component]
fn Probe() -> impl IntoElement {
    let actions = vec![HotkeyAction { id: "buy".into(), label: "BUY".into(), key: "f1".into(), variant: ButtonVariant::Accent }];
    view()
        .child(button().label("to-cobalt").on_press(|| theme::apply("cobalt").unwrap()))
        .child(h_stack().child(button().label("primary").variant(ButtonVariant::Primary)).child(button().label("outline")))
        .child(trading_hotkey_bar().actions(actions))
}

fn start() -> (Headless, Seen) {
    let config = EngineConfig { viewport: Size::new(px(390.0), px(844.0)), ..EngineConfig::new(Root::of::<Probe>().tokens(ely_base::theme::tokens("orthographic").unwrap())) };
    let mut app = Headless::start(config).unwrap();
    let seen = Seen::default();
    let log = seen.clone();
    app.observe(move |_: &str, batch: &MountBatch| log.lock().unwrap().extend(batch.items.iter().cloned()));
    app.first_render().unwrap();
    (app, seen)
}

fn structural(seen: &Seen) -> Vec<MountItem> {
    let items = seen.lock().unwrap();
    items.iter().filter(|i| matches!(i, MountItem::Create { .. } | MountItem::Remove { .. } | MountItem::Delete { .. })).cloned().collect()
}

fn styles(seen: &Seen) -> usize {
    seen.lock().unwrap().iter().filter(|i| matches!(i, MountItem::ViewStyle { .. })).count()
}

#[test]
fn theme_switch_restyles_without_rebuilding() {
    let (mut app, seen) = start();
    seen.lock().unwrap().clear();
    app.press("TO-COBALT").unwrap();
    assert!(app.settle(), "the app never settled");
    let structural = structural(&seen);
    assert!(structural.is_empty(), "a theme switch created or removed views: {structural:?}");
    assert!(styles(&seen) > 0, "a theme switch restyles nothing");
}

#[test]
fn system_dark_mode_rebuilds_nothing() {
    let (mut app, seen) = start();
    seen.lock().unwrap().clear();
    app.set_environment("dark", |e| e.color_scheme = ColorScheme::Dark).unwrap();
    assert!(app.settle(), "the app never settled");
    let structural = structural(&seen);
    assert!(structural.is_empty(), "dark mode created or removed views: {structural:?}");
}

#[test]
fn themes_are_listed_and_unknown_ones_fail() {
    let list = ely_base::Themes::list();
    assert_eq!(list.len(), 10);
    assert_eq!(list[0].id.as_ref(), "orthographic");
    assert!(theme::apply("nope").unwrap_err().contains("unknown theme"));
}
