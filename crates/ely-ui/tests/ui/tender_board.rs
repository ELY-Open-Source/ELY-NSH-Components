//! 0769 TenderBoard: generated from compose; renders and answers its checks.

use ely_logistics::{tender_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tender_board().rows(vec![vec!["LD-1".into(), "OSL-BGO".into(), "€820".into(), "DEC 12".into()], vec!["LD-2".into(), "OSL-TRD".into(), "€940".into(), "DEC 13".into()]]).on_decline(move |i: &u32| said.set(format!("decline {i}").into()))))
}

#[test]
fn tender_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LD-2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline 1").unwrap(), "missing {}; on screen: {:?}", "text:said:decline 1", app.screen().texts());
}
