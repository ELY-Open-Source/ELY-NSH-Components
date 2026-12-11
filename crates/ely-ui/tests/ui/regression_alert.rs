//! 2593 RegressionAlert: generated from compose; renders and answers its checks.

use ely_ai::{regression_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regression_alert().suite("Refunds").drop("0.84 to 0.71").ticks(vec!["R-11".into(), "R-12".into()]).scores(vec![0.84, 0.71]).baseline(0.82).on_mute(move || said.set("mute".into())))))
}

#[test]
fn regression_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.84 to 0.71").unwrap(), "missing {}; on screen: {:?}", "text:0.84 to 0.71", app.screen().texts());
    app.press("text:MUTE ALERT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute").unwrap(), "missing {}; on screen: {:?}", "text:said:mute", app.screen().texts());
}
