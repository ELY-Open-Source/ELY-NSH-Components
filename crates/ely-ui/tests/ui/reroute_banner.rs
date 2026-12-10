//! 1649 RerouteBanner: generated from compose; renders and answers its checks.

use ely_car::{reroute_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reroute_banner().minutes(6).on_take(move || said.set("take".into())))))
}

#[test]
fn reroute_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TAKE ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take").unwrap(), "missing {}; on screen: {:?}", "text:said:take", app.screen().texts());
}
