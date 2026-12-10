//! 2265 AlarmShelving: generated from compose; renders and answers its checks.

use ely_industry::{alarm_shelving};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_shelving().tag("LS-12").message("Level switch chatter").until("14:30").on_unshelve(move || said.set("back".into())))))
}

#[test]
fn alarm_shelving_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/14:30/").unwrap(), "missing {}; on screen: {:?}", "text:/14:30/", app.screen().texts());
    app.press("text:UNSHELVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:back").unwrap(), "missing {}; on screen: {:?}", "text:said:back", app.screen().texts());
}
