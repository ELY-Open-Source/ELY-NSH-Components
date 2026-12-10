//! 0441 StressTestTable: generated from compose; renders and answers its checks.

use ely_finance::{stress_test_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stress_test_table().scenarios(vec!["2008".into()]).impacts(vec![-18.0]).rows(vec![vec!["2008".into(), "-50% EQ".into(), "-18%".into(), "XLF".into()]])))
}

#[test]
fn stress_test_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-50% EQ").unwrap(), "missing {}; on screen: {:?}", "text:-50% EQ", app.screen().texts());
}
