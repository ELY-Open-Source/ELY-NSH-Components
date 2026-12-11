//! 2532 CitationChips: generated from compose; renders and answers its checks.

use ely_ai::{citation_chips};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(citation_chips().text("Fares rose 4%.").titles(vec!["Fare table 2026".into()]).domains(vec!["rail.example".into()]).snippets(vec!["Peak fares up".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn citation_chips_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/rail\\.example/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
