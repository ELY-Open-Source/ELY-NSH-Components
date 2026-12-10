//! 1289 GroupTrack: generated from compose; renders and answers its checks.

use ely_audio::{group_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_track().name("Drums").members(vec!["Kick".into(), "Snare".into()]).levels(vec![0.8, 0.6]).expanded(true).on_fold(move |v: &bool| said.set(format!("fold {v}").into())))))
}

#[test]
fn group_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FOLD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fold true").unwrap(), "missing {}; on screen: {:?}", "text:said:fold true", app.screen().texts());
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
}
