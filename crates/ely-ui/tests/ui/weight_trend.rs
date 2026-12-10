//! 0917 WeightTrend: generated from compose; renders and answers its checks.

use ely_medical::{weight_trend};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(weight_trend().weeks(vec!["W1".into(), "W2".into()]).weights(vec![84.0, 82.4]).goal(78.0).on_log(move |w: &f64| said.set(format!("log {w}").into()))))
}

#[test]
fn weight_trend_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Current weight 82.4 kg").unwrap(), "missing {}; on screen: {:?}", "label:Current weight 82.4 kg", app.screen().texts());
    app.press("text:LOG WEIGHT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log 82.4").unwrap(), "missing {}; on screen: {:?}", "text:said:log 82.4", app.screen().texts());
}
