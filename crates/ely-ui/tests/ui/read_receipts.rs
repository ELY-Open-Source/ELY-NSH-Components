//! 1854 ReadReceipts: generated from compose; renders and answers its checks.

use ely_social::{read_receipts};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(read_receipts().readers(vec!["Mara".into()]).times(vec!["09:30".into()]).total(3))))
}

#[test]
fn read_receipts_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
}
