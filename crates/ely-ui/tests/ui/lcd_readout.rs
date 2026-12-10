//! 0319 LcdReadout: a press turns the page; the lamp key switches the backlight.

use ely_base::lcd_readout;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            lcd_readout()
                .label("lcd")
                .lines(vec!["A".into(), "B".into(), "C".into(), "D".into()])
                .labels(vec!["light".into()])
                .on_page(move |i: &u32| said.set(format!("page {i}")))
                .on_backlight(move |on: &bool| said.set(format!("light {on}"))),
        )
}

#[test]
fn pages_and_backlight() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:lcd: A B").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:page 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:lcd: C D").unwrap());
    app.press("label:light").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:light false"), "{:?}", app.screen().texts());
}
