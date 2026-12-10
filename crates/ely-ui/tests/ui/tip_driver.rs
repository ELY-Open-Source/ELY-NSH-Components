//! 1742 TipDriver: generated from compose; renders and answers its checks.

use ely_travel::{tip_driver};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_driver().fare(20.0).on_tip(move |v: &f64| said.set(format!("tip {v}").into())))))
}

#[test]
fn tip_driver_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:15%").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/3\\.00/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tip 3").unwrap(), "missing {}; on screen: {:?}", "text:said:tip 3", app.screen().texts());
}
