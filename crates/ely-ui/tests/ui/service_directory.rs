//! 2413 ServiceDirectory: generated from compose; renders and answers its checks.

use ely_gov::{service_directory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_directory().topics(vec!["Housing".into(), "Business".into()]).services(vec!["Renew a lease".into(), "Register a firm".into()]).notes(vec!["Online".into(), "In person".into()]).groups(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn service_directory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Renew a lease$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Renew a lease$/i", app.screen().texts());
    assert!(!app.screen().matches("text:/^Register a firm$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^Register a firm$/i", app.screen().texts());
    app.press("text:/^Renew a lease$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
