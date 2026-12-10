//! 0728 PickPathMap: generated from compose; renders and answers its checks.

use ely_logistics::{pick_path_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pick_path_map().stops(vec!["A-01".into(), "C-04".into()]).points(vec![vec![2.0, 4.0], vec![18.0, 9.0]]).on_select(move |i: &u32| said.set(format!("stop {i}").into()))))
}

#[test]
fn pick_path_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:C-04").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop 1").unwrap(), "missing {}; on screen: {:?}", "text:said:stop 1", app.screen().texts());
}
