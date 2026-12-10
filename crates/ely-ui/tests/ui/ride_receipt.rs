//! 1743 RideReceipt: generated from compose; renders and answers its checks.

use ely_travel::{ride_receipt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_receipt().total("£14.20").on_download(move || said.set("download".into())))))
}

#[test]
fn ride_receipt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Download receipt/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
