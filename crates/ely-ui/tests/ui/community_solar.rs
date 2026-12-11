//! 2390 CommunitySolar: generated from compose; renders and answers its checks.

use ely_energy::{community_solar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_solar().project("Mill Creek Solar").share(2.5).on_manage(move || said.set("manage".into())))))
}

#[test]
fn community_solar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MANAGE SHARE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:manage").unwrap(), "missing {}; on screen: {:?}", "text:said:manage", app.screen().texts());
}
