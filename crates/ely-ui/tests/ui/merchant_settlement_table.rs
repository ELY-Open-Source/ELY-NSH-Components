//! 0539 MerchantSettlementTable: generated from compose; renders and answers its checks.

use ely_banking::{merchant_settlement_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(merchant_settlement_table().figures(vec!["$9,210.00".into()]).pages(3).on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn merchant_settlement_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$9,210.00").unwrap(), "missing {}; on screen: {:?}", "text:$9,210.00", app.screen().texts());
    app.press("label:Next page").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 2").unwrap(), "missing {}; on screen: {:?}", "text:said:page 2", app.screen().texts());
}
