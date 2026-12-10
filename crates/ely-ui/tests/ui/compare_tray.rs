//! 0626 CompareTray: generated from compose; renders and answers its checks.

use ely_commerce::{compare_tray};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(compare_tray().products(vec!["LAMP".into(), "DESK".into()]).features(vec!["WATTS".into()]).values(vec![vec!["9".into(), "12".into()]]).on_remove(move |i: &u32| said.set(format!("out {i}").into()))))
}

#[test]
fn compare_tray_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:COMPARE NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:WATTS").unwrap(), "missing {}; on screen: {:?}", "text:WATTS", app.screen().texts());
}
