//! 0375 OptionChain: generated from compose; renders and answers its checks.

use ely_finance::{option_chain};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(option_chain().expiries(vec!["JUN 20".into()]).rows(vec![vec!["4.10".into(), "4.20".into(), "185".into(), "0.80".into(), "0.85".into()]])
    .on_select(move |i: &u32| said.set(format!("strike {i}").into()))))
}

#[test]
fn option_chain_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:185").unwrap(), "missing {}; on screen: {:?}", "text:185", app.screen().texts());
    app.press("text:185").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:strike 0").unwrap(), "missing {}; on screen: {:?}", "text:said:strike 0", app.screen().texts());
}
