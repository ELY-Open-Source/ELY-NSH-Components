//! 0422 AnalystRatingBar: generated from compose; renders and answers its checks.

use ely_finance::{analyst_rating_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(analyst_rating_bar().counts(vec![10.0, 12.0, 6.0, 1.0, 1.0])))
}

#[test]
fn analyst_rating_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Analyst ratings").unwrap(), "missing {}; on screen: {:?}", "label:Analyst ratings", app.screen().texts());
}
