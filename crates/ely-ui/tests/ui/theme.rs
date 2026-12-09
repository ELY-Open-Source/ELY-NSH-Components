//! Theme switches and the system appearance restyle the tree without creating or removing views.

use ely_base::{ButtonVariant, StackVariant, button, stack, theme};
use ely_finance::{HotkeyAction, trading_hotkey_bar};
use nsh_core::{MountItem, platform::ColorScheme, prelude::*};

use crate::{Seen, start};

#[component]
fn Probe() -> impl IntoElement {
    let actions = vec![HotkeyAction { id: "buy".into(), label: "BUY".into(), key: "f1".into(), variant: ButtonVariant::Accent }];
    view()
        .child(button().label("to-cobalt").on_press(|| theme::apply("cobalt").unwrap()))
        .child(stack().variant(StackVariant::Row).child(button().label("primary").variant(ButtonVariant::Primary)).child(button().label("outline")))
        .child(trading_hotkey_bar().actions(actions))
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
    let (mut app, seen) = start::<Probe>();
    seen.lock().unwrap().clear();
    app.press("TO-COBALT").unwrap();
    assert!(app.settle(), "the app never settled");
    let structural = structural(&seen);
    assert!(structural.is_empty(), "a theme switch created or removed views: {structural:?}");
    assert!(styles(&seen) > 0, "a theme switch restyles nothing");
}

#[test]
fn system_dark_mode_rebuilds_nothing() {
    let (mut app, seen) = start::<Probe>();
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
