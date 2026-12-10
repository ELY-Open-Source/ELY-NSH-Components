//! 1079 CohortTable: generated from compose; renders and answers its checks.

use ely_saas::{cohort_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cohort_table().cohorts(vec!["Jan".into()]).periods(vec!["M0".into(), "M1".into()]).users(vec![vec![100.0, 42.0]]).revenue(vec![vec![100.0, 61.0]]).on_metric(move |i: &u32| said.set(format!("metric {i}").into()))))
}

#[test]
fn cohort_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:42.0%").unwrap(), "missing {}; on screen: {:?}", "text:42.0%", app.screen().texts());
    app.press("text:REVENUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:metric 1").unwrap(), "missing {}; on screen: {:?}", "text:said:metric 1", app.screen().texts());
    assert!(app.screen().matches("text:61.0%").unwrap(), "missing {}; on screen: {:?}", "text:61.0%", app.screen().texts());
}
