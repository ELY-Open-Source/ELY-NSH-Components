//! 2599 PreferencePair: generated from compose; renders and answers its checks.

use ely_ai::{PreferencePairEvent, preference_pair};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preference_pair().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).on_prefer(move |e: &PreferencePairEvent| { let PreferencePairEvent::Prefer(c, _) = e; said.set(format!("prefer {c}").into()) }))))
}

#[test]
fn preference_pair_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:A IS BETTER").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE VOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:prefer 0").unwrap(), "missing {}; on screen: {:?}", "text:said:prefer 0", app.screen().texts());
}
