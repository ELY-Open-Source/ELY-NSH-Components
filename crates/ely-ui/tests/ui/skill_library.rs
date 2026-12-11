//! 2576 SkillLibrary: generated from compose; renders and answers its checks.

use ely_ai::{skill_library};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(skill_library().names(vec!["PDF tools".into(), "Slide maker".into()]).notes(vec!["".into(), "".into()]).categories(vec!["Docs".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn skill_library_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Slide maker$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
