//! 2257 FmeaTable: generated from compose; renders and answers its checks.

use ely_industry::{fmea_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fmea_table().rows(vec![vec!["Seal leak".into(), "Fluid loss".into(), "8".into(), "3".into(), "4".into(), "=C1*D1*E1".into()]]))))
}

#[test]
fn fmea_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/96/").unwrap(), "missing {}; on screen: {:?}", "text:/96/", app.screen().texts());
}
