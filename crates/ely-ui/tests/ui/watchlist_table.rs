//! 0362 WatchlistTable: generated from compose; renders and answers its checks.

use ely_finance::{watchlist_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(watchlist_table().rows(vec![
    vec!["AAPL".into(), "189.30".into(), "+1.2%".into(), "52M".into()],
    vec!["MSFT".into(), "411.20".into(), "-0.4%".into(), "21M".into()],
]).on_select(move |i: &u32| said.set(format!("open {i}").into())).on_add(move || said.set("add".into()))))
}

#[test]
fn watchlist_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MSFT").unwrap(), "missing {}; on screen: {:?}", "text:MSFT", app.screen().texts());
    app.press("text:MSFT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
    app.press("label:Add symbol").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
