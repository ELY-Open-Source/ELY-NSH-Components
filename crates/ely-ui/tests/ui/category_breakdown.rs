//! 0480 CategoryBreakdown: generated from compose; renders and answers its checks.

use ely_banking::{category_breakdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_breakdown().categories(vec!["FOOD".into(), "RENT".into()]).amounts(vec![100.0, 300.0]).currency("USD")))
}

#[test]
fn category_breakdown_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:75%").unwrap(), "missing {}; on screen: {:?}", "text:75%", app.screen().texts());
    assert!(app.screen().matches("text:300.00").unwrap(), "missing {}; on screen: {:?}", "text:300.00", app.screen().texts());
}
