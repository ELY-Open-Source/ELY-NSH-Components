//! 0816 LaneProfitability: generated from compose; renders and answers its checks.

use ely_logistics::{lane_profitability};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(lane_profitability().lanes(vec!["OSL-BGO".into(), "OSL-TRD".into()]).volumes(vec![120.0, 80.0]).margins(vec![4.0, 11.5]).revenue(vec![98000.0, 61000.0]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn lane_profitability_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:11.5").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
