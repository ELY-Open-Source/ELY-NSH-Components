//! 2356 PowerPriceChart: generated from compose; renders and answers its checks.

use ely_energy::{power_price_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(power_price_chart().summary(vec!["€84.20".into()]))))
}

#[test]
fn power_price_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:€84.20").unwrap(), "missing {}; on screen: {:?}", "text:€84.20", app.screen().texts());
}
