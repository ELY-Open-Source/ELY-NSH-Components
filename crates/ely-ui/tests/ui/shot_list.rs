//! 1462 ShotList: generated from compose; renders and answers its checks.

use ely_video::{shot_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shot_list().shots(vec!["Wide pier".into(), "Close gull".into()]).specs(vec!["WS 24 mm".into(), "CU 85 mm".into()]).on_change(move |v: &Vec<String>| said.set(format!("done {}", v.len()).into())))))
}

#[test]
fn shot_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/close gull/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done 1").unwrap(), "missing {}; on screen: {:?}", "text:said:done 1", app.screen().texts());
}
