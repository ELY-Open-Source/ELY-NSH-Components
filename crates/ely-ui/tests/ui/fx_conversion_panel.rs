//! 0510 FxConversionPanel: generated from compose; renders and answers its checks.

use ely_banking::{fx_conversion_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(fx_conversion_panel().currencies(vec!["USD".into(), "EUR".into()]).rates(vec![1.0, 0.5]))))
}

#[test]
fn fx_conversion_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:You receive 50.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:You receive 50.00 EUR", app.screen().texts());
    app.press("label:Swap currencies").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:You receive 200.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:You receive 200.00 USD", app.screen().texts());
}
