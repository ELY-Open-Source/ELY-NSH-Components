//! 1443 RightsStatus: generated from compose; renders and answers its checks.

use ely_video::{rights_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rights_status().status(2).terms(vec!["Editorial".into(), "Worldwide".into(), "Dec 31".into()]).on_request(move || said.set("request".into())))))
}

#[test]
fn rights_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Worldwide").unwrap(), "missing {}; on screen: {:?}", "text:Worldwide", app.screen().texts());
    app.press("text:REQUEST CLEARANCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request").unwrap(), "missing {}; on screen: {:?}", "text:said:request", app.screen().texts());
}
