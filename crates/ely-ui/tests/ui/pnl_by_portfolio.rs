//! 2373 PnlByPortfolio: generated from compose; renders and answers its checks.

use ely_energy::{pnl_by_portfolio};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pnl_by_portfolio().total(412000.0).portfolios(vec!["Wind".into()]).pnl(vec![vec![300000.0], vec![112000.0]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn pnl_by_portfolio_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:412000").unwrap(), "missing {}; on screen: {:?}", "text:412000", app.screen().texts());
    app.press("text:300000").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
