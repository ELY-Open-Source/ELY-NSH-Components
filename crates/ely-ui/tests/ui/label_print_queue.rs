//! 0738 LabelPrintQueue: generated from compose; renders and answers its checks.

use ely_logistics::{label_print_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_print_queue().printer("ZEBRA 2").connected(true).rows(vec![vec!["SHIP-1Z9".into(), "1".into(), "QUEUED".into()]]).on_reprint(move |i: &u32| said.set(format!("reprint {i}").into()))))
}

#[test]
fn label_print_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHIP-1Z9").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REPRINT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reprint 0").unwrap(), "missing {}; on screen: {:?}", "text:said:reprint 0", app.screen().texts());
}
