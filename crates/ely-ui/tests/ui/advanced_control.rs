//! 2291 AdvancedControl: generated from compose; renders and answers its checks.

use ely_industry::{advanced_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(advanced_control().names(vec!["Top temp".into()]).values(vec![0.6]).targets(vec![0.5]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn advanced_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSED LOOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}
