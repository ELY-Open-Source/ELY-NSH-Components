//! 2427 PolicyQa: generated from compose; renders and answers its checks.

use ely_gov::{policy_qa};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_qa().authors(vec!["You".into(), "Help desk".into()]).messages(vec!["Who qualifies?".into(), "Residents of two years.".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").suggestions(vec!["How much?".into()]).on_ask(move |q: &String| said.set(format!("ask {q}").into())))))
}

#[test]
fn policy_qa_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Residents of two years.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Residents of two years.$/i", app.screen().texts());
    app.press("text:/^How much.$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask How much?").unwrap(), "missing {}; on screen: {:?}", "text:said:ask How much?", app.screen().texts());
}
