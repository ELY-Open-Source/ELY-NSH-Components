//! 1938 PrivacySettings: generated from compose; renders and answers its checks.

use ely_social::{privacy_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(privacy_settings().values(vec![0, 0, 1, 1, 1]).on_reset(move || said.set("reset".into())))))
}

#[test]
fn privacy_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}
