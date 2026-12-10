//! 2198 PlcTagTable: generated from compose; renders and answers its checks.

use ely_industry::{plc_tag_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(plc_tag_table().rows(vec![vec!["Pump_Run".into(), "DB10.DBX0.0".into(), "1".into(), "Good".into()]]))))
}

#[test]
fn plc_tag_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Pump_Run$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Pump_Run$/i", app.screen().texts());
    assert!(app.screen().matches("text:ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:ADDRESS", app.screen().texts());
}
