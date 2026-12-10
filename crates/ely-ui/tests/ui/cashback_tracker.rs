//! 0523 CashbackTracker: generated from compose; renders and answers its checks.

use ely_banking::{cashback_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cashback_tracker().total("$84.20").categories(vec!["FOOD".into()]).amounts(vec![40.0]).currency("USD")))
}

#[test]
fn cashback_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$84.20").unwrap(), "missing {}; on screen: {:?}", "text:$84.20", app.screen().texts());
}
