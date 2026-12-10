//! 2292 ModelPrediction: generated from compose; renders and answers its checks.

use ely_industry::{model_prediction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_prediction().ticks(vec!["+1".into(), "+2".into()]).actual(vec![41.0]).forecast(vec![41.0, 43.0]).band(vec![vec![40.0, 41.0], vec![42.0, 45.0]]).error(2.4))))
}

#[test]
fn model_prediction_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Model error .*2\\.4/").unwrap(), "missing {}; on screen: {:?}", "label:/Model error .*2\\.4/", app.screen().texts());
}
