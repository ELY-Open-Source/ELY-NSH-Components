//! 2180 ProfilerOverlay: generated from compose; renders and answers its checks.

use ely_game::{profiler_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profiler_overlay().systems(vec!["Physics".into()]).ms(vec![1.2]).on_hold(move |v: &bool| said.set(format!("hold {v}").into())))))
}

#[test]
fn profiler_overlay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FREEZE FRAME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hold true").unwrap(), "missing {}; on screen: {:?}", "text:said:hold true", app.screen().texts());
}
