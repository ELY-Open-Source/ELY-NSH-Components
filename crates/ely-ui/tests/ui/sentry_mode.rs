//! 1688 SentryMode: generated from compose; renders and answers its checks.

use ely_car::{sentry_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sentry_mode().events(vec!["Person near door".into()]).times(vec!["02:14".into()]).on_change(move |v: &bool| said.set(format!("sentry {v}").into())))))
}

#[test]
fn sentry_mode_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Sentry mode/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sentry true").unwrap(), "missing {}; on screen: {:?}", "text:said:sentry true", app.screen().texts());
}
