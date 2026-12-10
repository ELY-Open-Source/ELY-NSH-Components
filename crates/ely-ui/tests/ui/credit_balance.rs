//! 1113 CreditBalance: generated from compose; renders and answers its checks.

use ely_saas::{credit_balance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(credit_balance().balance(300.0).currency("USD").burn(vec![10.0, 20.0]).on_buy(move |v: &f64| said.set(format!("buy {v}").into())))))
}

#[test]
fn credit_balance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/[^0-9]20 days/").unwrap(), "missing {}; on screen: {:?}", "text:/[^0-9]20 days/", app.screen().texts());
    app.press("text:ADD CREDITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy 100").unwrap(), "missing {}; on screen: {:?}", "text:said:buy 100", app.screen().texts());
}
