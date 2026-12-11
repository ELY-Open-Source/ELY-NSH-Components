//! 2637 QualityMonitor: generated from compose; renders and answers its checks.

use ely_ai::{quality_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quality_monitor().figures(vec!["0.91".into(), "0.88".into(), "0.99".into()]).days(vec!["Mon".into(), "Tue".into()]).scores(vec![vec![0.92, 0.91], vec![0.9, 0.7]]).floor(0.8))))
}

#[test]
fn quality_monitor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Quality floor Below floor/i").unwrap(), "missing {}; on screen: {:?}", "label:/Quality floor Below floor/i", app.screen().texts());
    assert!(app.screen().matches("text:0.88").unwrap(), "missing {}; on screen: {:?}", "text:0.88", app.screen().texts());
}
