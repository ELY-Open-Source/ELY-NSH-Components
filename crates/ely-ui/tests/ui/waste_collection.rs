//! 2509 WasteCollection: generated from compose; renders and answers its checks.

use ely_gov::{waste_collection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waste_collection().next(0.0).bins(vec!["Kitchen waste".into()]).dates(vec!["Daily 07:00".into()]).on_remind(move |b: &bool| said.set(format!("remind {b}").into())))))
}

#[test]
fn waste_collection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Kitchen waste$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Kitchen waste$/i", app.screen().texts());
    app.press("label:/Pickup reminders/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remind true").unwrap(), "missing {}; on screen: {:?}", "text:said:remind true", app.screen().texts());
}
