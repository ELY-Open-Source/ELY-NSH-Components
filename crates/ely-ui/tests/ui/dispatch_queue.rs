//! 2490 DispatchQueue: generated from compose; renders and answers its checks.

use ely_gov::{dispatch_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(dispatch_queue().calls(vec![vec!["P2".into(), "Theft".into(), "8 Quay St".into(), "4 min".into()], vec!["P1".into(), "Assault".into(), "1 Elm Rd".into(), "1 min".into()]]).on_take(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[test]
fn dispatch_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Assault$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Assault$/i", app.screen().texts());
    app.press("text:/^Assault$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take 1").unwrap(), "missing {}; on screen: {:?}", "text:said:take 1", app.screen().texts());
}
