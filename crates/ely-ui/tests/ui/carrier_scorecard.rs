//! 0800 CarrierScorecard: generated from compose; renders and answers its checks.

use ely_logistics::{carrier_scorecard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carrier_scorecard().carriers(vec!["NORDPOST".into()]).scores(vec![vec![96.0, 88.0, 70.0, 91.0, 99.0]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn carrier_scorecard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NORDPOST >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
