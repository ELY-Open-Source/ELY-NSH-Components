//! 1340 TimeStretch: generated from compose; renders and answers its checks.

use ely_audio::{time_stretch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_stretch().tempo(120.0).ratio(2.0).methods(vec!["Beats".into(), "Tonal".into()]))))
}

#[test]
fn time_stretch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:60.0").unwrap(), "missing {}; on screen: {:?}", "text:60.0", app.screen().texts());
}
