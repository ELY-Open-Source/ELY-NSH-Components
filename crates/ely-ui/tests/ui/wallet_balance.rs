//! 2051 WalletBalance: generated from compose; renders and answers its checks.

use ely_media::{wallet_balance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wallet_balance().balance(40.0).currency("USD").amounts(vec!["$10".into(), "$25".into()]).on_top_up(move |i: &u32| said.set(format!("top {i}").into())))))
}

#[test]
fn wallet_balance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:$25").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:top 1").unwrap(), "missing {}; on screen: {:?}", "text:said:top 1", app.screen().texts());
}
