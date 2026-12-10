//! 2095 LoadingTips: generated from compose; renders and answers its checks.

use ely_game::{loading_tips};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loading_tips().tips(vec!["Duck.".into(), "Roll.".into()]).on_change(move |i: &u32| said.set(format!("tip {i}").into())))))
}

#[test]
fn loading_tips_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT TIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tip 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tip 1", app.screen().texts());
    assert!(app.screen().matches("text:Roll.").unwrap(), "missing {}; on screen: {:?}", "text:Roll.", app.screen().texts());
}
