//! 0414 CurrencyExposure: generated from compose; renders and answers its checks.

use ely_finance::{currency_exposure};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(currency_exposure().currencies(vec!["EUR".into()]).gross(vec![20.0]).hedged(vec![50.0]).base(0.6)))
}

#[test]
fn currency_exposure_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:50%").unwrap(), "missing {}; on screen: {:?}", "text:50%", app.screen().texts());
}
