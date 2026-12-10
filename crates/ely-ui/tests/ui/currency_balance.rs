//! 2149 CurrencyBalance: generated from compose; renders and answers its checks.

use ely_game::{currency_balance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(currency_balance().names(vec!["Gold".into(), "Gems".into()]).amounts(vec![1200.0, 40.0]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[test]
fn currency_balance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Gems/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1", app.screen().texts());
}
