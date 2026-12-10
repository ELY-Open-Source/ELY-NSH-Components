//! 1236 ResourceDetail: generated from compose; renders and answers its checks.

use ely_devtools::{resource_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_detail().name("web-1").terms(vec!["Zone".into()]).details(vec!["eu-1a".into()]).activity(vec!["Created".into()]).times(vec!["09:12".into()]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn resource_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:eu-1a").unwrap(), "missing {}; on screen: {:?}", "text:eu-1a", app.screen().texts());
    app.press("text:ACTIVITY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:09:12").unwrap(), "missing {}; on screen: {:?}", "text:09:12", app.screen().texts());
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 0").unwrap(), "missing {}; on screen: {:?}", "text:said:act 0", app.screen().texts());
}
