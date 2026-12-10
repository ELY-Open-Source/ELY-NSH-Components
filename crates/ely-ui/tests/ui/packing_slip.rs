//! 0692 PackingSlip: generated from compose; renders and answers its checks.

use ely_commerce::{packing_slip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(packing_slip().store("NORD").order("NS-1").rows(vec![vec!["LP-1".into(), "LAMP".into(), "1".into()]]).on_print(move || said.set("print".into()))))
}

#[test]
fn packing_slip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LP-1").unwrap(), "missing {}; on screen: {:?}", "text:LP-1", app.screen().texts());
    app.press("text:PRINT SLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}
