//! 1150 StatusPage: generated from compose; renders and answers its checks.

use ely_saas::{status_page};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(status_page().parts(vec!["API".into(), "Web".into()]).states(vec![0, 1]).days(vec!["1".into()]).uptime(vec![vec![100.0], vec![98.0]]).incidents(vec!["Slow web".into()]).times(vec!["1 Dec".into()]).on_incident(move |i: &u32| said.set(format!("inc {i}").into())))))
}

#[test]
fn status_page_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SOME DEGRADED").unwrap(), "missing {}; on screen: {:?}", "text:SOME DEGRADED", app.screen().texts());
    app.press("text:/slow web/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:inc 0").unwrap(), "missing {}; on screen: {:?}", "text:said:inc 0", app.screen().texts());
}
