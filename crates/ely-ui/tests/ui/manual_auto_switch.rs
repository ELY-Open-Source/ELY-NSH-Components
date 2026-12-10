//! 2199 ManualAutoSwitch: generated from compose; renders and answers its checks.

use ely_industry::{manual_auto_switch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(manual_auto_switch().tag("FIC-12").mode(1).on_change(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn manual_auto_switch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Automatic loop").unwrap(), "missing {}; on screen: {:?}", "text:Automatic loop", app.screen().texts());
    assert!(app.screen().matches("label:/Mode lock/").unwrap(), "missing {}; on screen: {:?}", "label:/Mode lock/", app.screen().texts());
}
