//! 1138 DangerZone: generated from compose; renders and answers its checks.

use ely_saas::{danger_zone};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(danger_zone().workspace("acme").on_archive(move || said.set("archive".into())))))
}

#[test]
fn danger_zone_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ARCHIVE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ARCHIVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:archive").unwrap(), "missing {}; on screen: {:?}", "text:said:archive", app.screen().texts());
}
