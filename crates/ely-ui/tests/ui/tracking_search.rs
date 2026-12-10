//! 0705 TrackingSearch: generated from compose; renders and answers its checks.

use ely_logistics::{tracking_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tracking_search().recent(vec!["1Z999AA10123".into()]).on_track(move |n: &String| said.set(format!("track {n}").into()))))
}

#[test]
fn tracking_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1Z999AA10123").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track 1Z999AA10123").unwrap(), "missing {}; on screen: {:?}", "text:said:track 1Z999AA10123", app.screen().texts());
}
