//! 2191 ConveyorView: generated from compose; renders and answers its checks.

use ely_industry::{conveyor_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conveyor_view().name("CV-2").zones(vec!["Infeed".into(), "Scale".into()]).loaded(vec![1]).rate(42).on_start(move || said.set("start".into())))))
}

#[test]
fn conveyor_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Scale Loaded/").unwrap(), "missing {}; on screen: {:?}", "label:/Scale Loaded/", app.screen().texts());
    app.press("label:Run").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
