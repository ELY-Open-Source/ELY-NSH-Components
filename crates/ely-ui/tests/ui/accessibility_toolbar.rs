//! 2430 AccessibilityToolbar: generated from compose; renders and answers its checks.

use ely_gov::{accessibility_toolbar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(accessibility_toolbar().on_contrast(move |b: &bool| said.set(format!("contrast {b}").into()))))
}

#[test]
fn accessibility_toolbar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGH CONTRAST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:contrast true").unwrap(), "missing {}; on screen: {:?}", "text:said:contrast true", app.screen().texts());
}
