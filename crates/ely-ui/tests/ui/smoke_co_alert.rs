//! 1549 SmokeCoAlert: generated from compose; renders and answers its checks.

use ely_home::{smoke_co_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smoke_co_alert().room("Kitchen").ppm(4.0).breached(true).on_silence(move || said.set("silence".into())))))
}

#[test]
fn smoke_co_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SILENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:silence").unwrap(), "missing {}; on screen: {:?}", "text:said:silence", app.screen().texts());
}
