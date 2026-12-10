//! 1305 SidechainRouting: generated from compose; renders and answers its checks.

use ely_audio::{sidechain_routing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sidechain_routing().sources(vec!["Kick".into(), "Snare".into()]).filter(80.0).level(0.5).on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[test]
fn sidechain_routing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AUDITION KEY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen true").unwrap(), "missing {}; on screen: {:?}", "text:said:listen true", app.screen().texts());
}
