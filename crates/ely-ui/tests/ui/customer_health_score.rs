//! 1153 CustomerHealthScore: generated from compose; renders and answers its checks.

use ely_saas::{customer_health_score};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_health_score().account("Acme").score(35.0).factors(vec!["Logins".into()]).values(vec![0.3]).trend(vec![50.0, 35.0])))
}

#[test]
fn customer_health_score_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:At risk").unwrap(), "missing {}; on screen: {:?}", "text:At risk", app.screen().texts());
    assert!(app.screen().matches("text:30%").unwrap(), "missing {}; on screen: {:?}", "text:30%", app.screen().texts());
}
