//! 2436 EventStream: generated from compose; renders and answers its checks.

use ely_gov::{event_stream};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_stream().sources(vec!["Sensor 14".into()]).events(vec!["Manhole cover lifted".into()]).kinds(vec!["Roads".into()]).times(vec!["09:12".into()]).live(true))))
}

#[test]
fn event_stream_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Manhole cover lifted$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Manhole cover lifted$/i", app.screen().texts());
    assert!(app.screen().matches("label:/Event stream Live/i").unwrap(), "missing {}; on screen: {:?}", "label:/Event stream Live/i", app.screen().texts());
}
