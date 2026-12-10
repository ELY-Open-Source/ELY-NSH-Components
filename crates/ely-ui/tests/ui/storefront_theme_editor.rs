//! 0698 StorefrontThemeEditor: generated from compose; renders and answers its checks.

use ely_commerce::{storefront_theme_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(storefront_theme_editor().color("#ff5a1f").fonts(vec!["GROTESK".into()]).on_publish(move |v: &Vec<String>| said.set(format!("theme {}", v[0]).into()))))
}

#[test]
fn storefront_theme_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH THEME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:theme #ff5a1f").unwrap(), "missing {}; on screen: {:?}", "text:said:theme #ff5a1f", app.screen().texts());
}
