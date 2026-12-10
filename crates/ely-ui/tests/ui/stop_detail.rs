//! 1751 StopDetail: generated from compose; renders and answers its checks.

use ely_travel::{stop_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stop_detail().name("Mill Lane").on_save(move || said.set("save".into())))))
}

#[test]
fn stop_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Save stop/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}
