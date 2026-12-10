//! 1828 TravelDocuments: generated from compose; renders and answers its checks.

use ely_travel::{travel_documents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_documents().files(vec!["passport.pdf".into()]).sizes(vec![240000.0]).on_add(move || said.set("add".into())))))
}

#[test]
fn travel_documents_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/passport/i").unwrap(), "missing {}; on screen: {:?}", "text:/passport/i", app.screen().texts());
    app.press("text:ADD DOCUMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
