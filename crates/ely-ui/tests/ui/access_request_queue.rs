//! 1091 AccessRequestQueue: generated from compose; renders and answers its checks.

use ely_saas::{access_request_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(access_request_queue().people(vec!["Ana".into(), "Ben".into()]).resources(vec!["Billing".into(), "Analytics".into()]).reasons(vec!["Invoices".into(), "Q4 review".into()]).times(vec!["1h".into(), "2h".into()]).on_deny(move |i: &u32| said.set(format!("deny {i}").into())))))
}

#[test]
fn access_request_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Q4 review").unwrap(), "missing {}; on screen: {:?}", "text:Q4 review", app.screen().texts());
    app.press("text:DENY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deny 1").unwrap(), "missing {}; on screen: {:?}", "text:said:deny 1", app.screen().texts());
}
