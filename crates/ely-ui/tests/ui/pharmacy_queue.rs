//! 0903 PharmacyQueue: generated from compose; renders and answers its checks.

use ely_medical::{pharmacy_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_queue().orders(vec!["RX-4812 Lie".into()]).lanes(vec![1]).wait("12 MIN")))
}

#[test]
fn pharmacy_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RX-4812 LIE").unwrap(), "missing {}; on screen: {:?}", "text:RX-4812 LIE", app.screen().texts());
    assert!(app.screen().matches("text:12 MIN").unwrap(), "missing {}; on screen: {:?}", "text:12 MIN", app.screen().texts());
}
