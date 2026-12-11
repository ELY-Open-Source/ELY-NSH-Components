//! 2471 SignalTiming: generated from compose; renders and answers its checks.

use ely_gov::{signal_timing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(signal_timing().junction("5th and Main").phases(vec!["North-south".into(), "East-west".into()]).greens(vec![40.0, 30.0]).on_apply(move |g: &Vec<f64>| said.set(format!("apply {}", g.len()).into())))))
}

#[test]
fn signal_timing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^5th and Main$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^5th and Main$/i", app.screen().texts());
    app.press("text:APPLY TIMING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 2").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 2", app.screen().texts());
}
