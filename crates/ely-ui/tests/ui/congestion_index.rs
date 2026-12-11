//! 2473 CongestionIndex: generated from compose; renders and answers its checks.

use ely_gov::{congestion_index};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(congestion_index().index(6.4).change("+0.8").today(vec![3.0, 6.4]).usual(vec![3.2, 5.1]).hours(vec!["07".into(), "08".into()]))))
}

#[test]
fn congestion_index_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^6.4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^6.4$/i", app.screen().texts());
    assert!(app.screen().matches("text:HEAVY").unwrap(), "missing {}; on screen: {:?}", "text:HEAVY", app.screen().texts());
}
