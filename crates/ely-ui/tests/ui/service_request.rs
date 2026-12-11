//! 2388 ServiceRequest: generated from compose; renders and answers its checks.

use ely_energy::{service_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_request().steps(vec!["Request received".into()]).times(vec!["Dec 2".into()]).on_new(move || said.set("new".into())))))
}

#[test]
fn service_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Request received/i").unwrap(), "missing {}; on screen: {:?}", "text:/Request received/i", app.screen().texts());
    app.press("text:NEW REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:new").unwrap(), "missing {}; on screen: {:?}", "text:said:new", app.screen().texts());
}
