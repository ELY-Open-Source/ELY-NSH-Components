//! 1281 SignatureTrack: generated from compose; renders and answers its checks.

use ely_audio::{signature_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signature_track().meters(vec!["4/4".into(), "7/8".into()]).bars(vec![1, 17]).changes(vec![0, 1]).tempo(120.0).on_select(move |i: &u32| said.set(format!("change {i}").into())))))
}

#[test]
fn signature_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:17").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change 1").unwrap(), "missing {}; on screen: {:?}", "text:said:change 1", app.screen().texts());
}
