//! 0411 TaxLotTable: generated from compose; renders and answers its checks.

use ely_finance::{tax_lot_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_lot_table().lots(vec![vec!["2021-03-04".into(), "10".into(), "1200".into(), "1893".into(), "693".into(), "LONG".into()]]).gains(vec![693.0])
    .on_pick(move |p: &Vec<u32>| said.set(format!("pick {}", p.len()).into()))))
}

#[test]
fn tax_lot_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2021-03-04").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
    assert!(app.screen().matches("text:693").unwrap(), "missing {}; on screen: {:?}", "text:693", app.screen().texts());
}
