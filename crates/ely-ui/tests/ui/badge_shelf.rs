//! 1031 BadgeShelf: generated from compose; renders and answers its checks.

use ely_education::{badge_shelf};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(badge_shelf().badges(vec!["First quiz".into(), "Night owl".into()]).earned(vec![0]).rules(vec!["Finish a quiz.".into(), "Study after 22:00.".into()]).on_select(move |i: &u32| said.set(format!("badge {i}").into()))))
}

#[test]
fn badge_shelf_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Night owl").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:badge 1").unwrap(), "missing {}; on screen: {:?}", "text:said:badge 1", app.screen().texts());
    assert!(app.screen().matches("text:Study after 22:00.").unwrap(), "missing {}; on screen: {:?}", "text:Study after 22:00.", app.screen().texts());
}
