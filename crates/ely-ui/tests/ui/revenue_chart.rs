//! 2025 RevenueChart: generated from compose; renders and answers its checks.

use ely_media::{revenue_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(revenue_chart().months(vec!["Jan".into()]).values(vec![vec![10.0], vec![5.0]]).currency("EUR"))))
}

#[test]
fn revenue_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/15/").unwrap(), "missing {}; on screen: {:?}", "label:/15/", app.screen().texts());
}
