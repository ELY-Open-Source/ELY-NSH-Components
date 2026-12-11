//! 2632 ModelAllowlist: generated from compose; renders and answers its checks.

use ely_ai::{model_allowlist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_allowlist().models(vec!["Atlas".into(), "Lumen".into()]).providers(vec!["Acme".into(), "Orbit".into()]).allowed(vec!["Atlas".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {}", v.len()).into())))))
}

#[test]
fn model_allowlist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE ALLOWLIST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1", app.screen().texts());
}
