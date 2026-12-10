//! 2150 CurrencyPacks: generated from compose; renders and answers its checks.

use ely_game::{currency_packs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(currency_packs().amounts(vec![100, 500]).prices(vec!["$1".into(), "$5".into()]).best(1).on_buy(move |i: &u32| said.set(format!("buy {i}").into())))))
}

#[test]
fn currency_packs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:$5").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy 1").unwrap(), "missing {}; on screen: {:?}", "text:said:buy 1", app.screen().texts());
}
