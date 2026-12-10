//! 1397 KeyframeLane: generated from compose; renders and answers its checks.

use ely_video::{keyframe_lane};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(keyframe_lane().parameters(vec!["Opacity".into(), "Scale".into()]).values(vec![0.0, 100.0]).times(vec!["00:00".into(), "00:02".into()]).on_key(move |k: &u32| said.set(format!("key {k}").into())))))
}

#[test]
fn keyframe_lane_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 2").unwrap(), "missing {}; on screen: {:?}", "text:said:key 2", app.screen().texts());
}
