//! 1398 MarkerList: generated from compose; renders and answers its checks.

use ely_video::{marker_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(marker_list().markers(vec![vec!["00:00:04:12".into(), "Cue music".into(), "".into()]]).on_select(move |i: &u32| said.set(format!("marker {i}").into())))))
}

#[test]
fn marker_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/cue music/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:marker 0").unwrap(), "missing {}; on screen: {:?}", "text:said:marker 0", app.screen().texts());
}
