//! 1492 MultistreamTargets: generated from compose; renders and answers its checks.

use ely_video::{MultistreamTargetsEvent, multistream_targets};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(multistream_targets().targets(vec!["Twitch".into(), "YouTube".into()]).on(vec![0]).states(vec![0, 3]).on_toggle(move |e: &MultistreamTargetsEvent| if let MultistreamTargetsEvent::Toggle(i, v) = e { said.set(format!("toggle {i} {v}").into()) }))))
}

#[test]
fn multistream_targets_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/YouTube/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:toggle 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:toggle 1 true", app.screen().texts());
}
