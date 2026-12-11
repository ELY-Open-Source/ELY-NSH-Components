//! 2500 MissingPersonAlert: generated from compose; renders and answers its checks.

use ely_gov::{missing_person_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(missing_person_alert().name("Li Ming").facts(vec!["8".into(), "128 cm".into()]).notice("Last seen near Riverside Park at 16:00.").on_share(move || said.set("share".into())))))
}

#[test]
fn missing_person_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^128 cm$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^128 cm$/i", app.screen().texts());
    app.press("text:SHARE ALERT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
