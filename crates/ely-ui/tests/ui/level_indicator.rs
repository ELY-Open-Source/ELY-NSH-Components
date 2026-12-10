//! 1454 LevelIndicator: generated from compose; renders and answers its checks.

use ely_video::{level_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(level_indicator().roll(2.5).pitch(-1.5).on_calibrate(move || said.set("calibrate".into())))))
}

#[test]
fn level_indicator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/-1.5/").unwrap(), "missing {}; on screen: {:?}", "label:/-1.5/", app.screen().texts());
    app.press("text:CALIBRATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:calibrate").unwrap(), "missing {}; on screen: {:?}", "text:said:calibrate", app.screen().texts());
}
