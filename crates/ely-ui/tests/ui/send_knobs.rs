//! 1295 SendKnobs: generated from compose; renders and answers its checks.

use ely_audio::{send_knobs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(send_knobs().sends(vec!["Verb".into(), "Echo".into()]).levels(vec![0.3, 0.1]).taps(vec![0, 1]).on_tap(move |e: &ely_audio::SendKnobsEvent| { if let ely_audio::SendKnobsEvent::Tap(i, k) = e { said.set(format!("tap {i} {k}").into()) } }))))
}

#[test]
fn send_knobs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRE >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tap 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tap 0 1", app.screen().texts());
}
