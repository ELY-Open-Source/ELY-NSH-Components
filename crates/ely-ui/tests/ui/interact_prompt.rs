//! 2088 InteractPrompt: generated from compose; renders and answers its checks.

use ely_nsh_game::{interact_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interact_prompt().keys(vec!["E".into()]).action("Open").on_act(move || said.set("act".into())))))
}

#[test]
fn interact_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act").unwrap(), "missing {}; on screen: {:?}", "text:said:act", app.screen().texts());
}
