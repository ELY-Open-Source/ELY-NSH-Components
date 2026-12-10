//! 2060 PushNotificationComposer: generated from compose; renders and answers its checks.

use ely_media::{push_notification_composer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(push_notification_composer().audiences(vec!["All".into(), "Local".into()]).reach(vec![900, 120]))))
}

#[test]
fn push_notification_composer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOCAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/120/").unwrap(), "missing {}; on screen: {:?}", "text:/120/", app.screen().texts());
}
