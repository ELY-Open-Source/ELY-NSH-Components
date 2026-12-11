//! 2307 OutageTicket: generated from compose; renders and answers its checks.

use ely_energy::{outage_ticket};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_ticket().id("OT-4471").stage(1).on_stage(move |s: &u32| said.set(format!("stage {s}").into())))))
}

#[test]
fn outage_ticket_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADVANCE STAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stage 2").unwrap(), "missing {}; on screen: {:?}", "text:said:stage 2", app.screen().texts());
}
