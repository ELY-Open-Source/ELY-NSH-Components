//! 0001 Button: presses, and touch targets grown to 44 pt on touch idioms.

use ely_base::{Size, StackVariant, button, stack};
use nsh_core::{EdgeInsets, MountItem, prelude::*};
use nsh_testing::Headless;

use crate::{Seen, frame, start};

#[component]
fn Probe() -> impl IntoElement {
    let pressed = signal(0);
    view()
        .child(button().label("tall").on_press(move || pressed.update(|n| *n += 1)))
        .child(stack().variant(StackVariant::Row).child(button().label("i").size(Size::Small)))
        .child(button().label("off").disabled(true).on_press(move || pressed.update(|n| *n += 1)))
        .child(text(move || format!("pressed:{}", pressed.get())))
}

/// The hit slop the platforms last got for the pressable view showing `label`.
fn slop(app: &Headless, seen: &Seen, label: &str) -> EdgeInsets {
    let id = app.screen().press_target(label).unwrap().unwrap();
    seen.lock().unwrap().iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.hit_slop),
        _ => None,
    }).unwrap_or_default()
}

#[test]
fn presses_report_unless_disabled() {
    let (mut app, _) = start::<Probe>();
    app.press("TALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pressed:1"));
    assert!(!app.screen().enabled("OFF").unwrap());
}

#[test]
fn touch_idiom_widens_a_40pt_button_to_44pt() {
    let (app, seen) = start::<Probe>();
    let tall = slop(&app, &seen, "TALL");
    assert_eq!((tall.top, tall.bottom), (px(2.0), px(2.0)));
}

#[test]
fn touch_idiom_widens_a_narrow_button_to_44pt_both_ways() {
    let (app, seen) = start::<Probe>();
    let size = frame(&seen, app.screen().press_target("I").unwrap().unwrap()).size;
    let slop = slop(&app, &seen, "I");
    assert!(size.width.0 < 44.0, "the probe button is not narrow: {size:?}");
    assert_eq!(size.width + slop.left + slop.right, px(44.0));
    assert_eq!(size.height + slop.top + slop.bottom, px(44.0));
}
