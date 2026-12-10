//! 1931 CallQuality: generated from compose; renders and answers its checks.

use ely_social::{call_quality};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_quality().bars(3).figures(vec!["42 ms".into(), "0.4%".into(), "1.2 Mb/s".into()]).on_details(move |v: &bool| said.set(format!("details {v}").into())))))
}

#[test]
fn call_quality_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOW STATS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:details true").unwrap(), "missing {}; on screen: {:?}", "text:said:details true", app.screen().texts());
}
