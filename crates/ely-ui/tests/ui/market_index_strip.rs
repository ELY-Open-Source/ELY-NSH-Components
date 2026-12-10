//! 0364 MarketIndexStrip: generated from compose; renders and answers its checks.

use ely_finance::{market_index_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_index_strip().regions(vec![vec!["SPX|5,321.4|+0.6%".into()], vec!["DAX|18,402.1|-0.2%".into()]])
    .on_region(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[test]
fn market_index_strip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SPX").unwrap(), "missing {}; on screen: {:?}", "text:SPX", app.screen().texts());
    app.press("text:EUROPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region 1").unwrap(), "missing {}; on screen: {:?}", "text:said:region 1", app.screen().texts());
    assert!(app.screen().matches("text:DAX").unwrap(), "missing {}; on screen: {:?}", "text:DAX", app.screen().texts());
}
