//! 1211 SloBurnChart: generated from compose; renders and answers its checks.

use ely_devtools::{slo_burn_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slo_burn_chart().days(vec!["1".into(), "2".into()]).remaining(vec![100.0, 80.0]).target(99.9).burn(2.0))))
}

#[test]
fn slo_burn_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FAST BUDGET BURN").unwrap(), "missing {}; on screen: {:?}", "text:FAST BUDGET BURN", app.screen().texts());
}
