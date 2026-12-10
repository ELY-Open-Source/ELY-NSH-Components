//! 1404 MulticamAngles: generated from compose; renders and answers its checks.

use ely_video::{multicam_angles};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multicam_angles().angles(vec!["Wide".into(), "Close".into()]).on_cut(move |i: &u32| said.set(format!("cut {i}").into())))))
}

#[test]
fn multicam_angles_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cut 1").unwrap(), "missing {}; on screen: {:?}", "text:said:cut 1", app.screen().texts());
}
