//! 1495 DonationAlert: generated from compose; renders and answers its checks.

use ely_video::{donation_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(donation_alert().minimum(5.0).on_speak(move |v: &bool| said.set(format!("speak {v}").into())))))
}

#[test]
fn donation_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:READ ALOUD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:speak true").unwrap(), "missing {}; on screen: {:?}", "text:said:speak true", app.screen().texts());
}
