//! 2359 BidCurveEditor: generated from compose; renders and answers its checks.

use ely_energy::{bid_curve_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bid_curve_editor().points(vec![0.0, 0.1, 1.0, 0.9]).on_submit(move |p: &Vec<f64>| said.set(format!("submit {}", p.len()).into())))))
}

#[test]
fn bid_curve_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT CURVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit 4").unwrap(), "missing {}; on screen: {:?}", "text:said:submit 4", app.screen().texts());
}
