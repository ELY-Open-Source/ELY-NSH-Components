//! 1902 GroupSettings: generated from compose; renders and answers its checks.

use ely_social::{group_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_settings().name("Night Runners").on_privacy(move |i: &u32| said.set(format!("privacy {i}").into())))))
}

#[test]
fn group_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIDDEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:privacy 2").unwrap(), "missing {}; on screen: {:?}", "text:said:privacy 2", app.screen().texts());
}
