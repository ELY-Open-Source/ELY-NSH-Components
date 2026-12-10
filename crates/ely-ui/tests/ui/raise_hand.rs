//! 0952 RaiseHand: generated from compose; renders and answers its checks.

use ely_education::{raise_hand};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(raise_hand().names(vec!["Omar".into(), "Lina".into()]).waits(vec!["2 min".into(), "1 min".into()]).on_call(move |i: &u32| said.set(format!("call {i}").into()))))
}

#[test]
fn raise_hand_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call 0").unwrap(), "missing {}; on screen: {:?}", "text:said:call 0", app.screen().texts());
    assert!(!app.screen().matches("text:OMAR").unwrap(), "still shows {}; on screen: {:?}", "text:OMAR", app.screen().texts());
    assert!(app.screen().matches("text:LINA").unwrap(), "missing {}; on screen: {:?}", "text:LINA", app.screen().texts());
}
