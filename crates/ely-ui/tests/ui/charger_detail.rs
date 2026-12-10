//! 1696 ChargerDetail: generated from compose; renders and answers its checks.

use ely_car::{charger_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charger_detail().name("Quay Car Park").address("1 Quay St").on_go(move || said.set("go".into())))))
}

#[test]
fn charger_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NAVIGATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go").unwrap(), "missing {}; on screen: {:?}", "text:said:go", app.screen().texts());
}
