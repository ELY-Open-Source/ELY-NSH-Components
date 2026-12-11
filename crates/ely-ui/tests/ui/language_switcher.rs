//! 2431 LanguageSwitcher: generated from compose; renders and answers its checks.

use ely_gov::{language_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(language_switcher().natives(vec!["English".into(), "Español".into()]).names(vec!["English".into(), "Spanish".into()]).on_change(move |i: &u32| said.set(format!("lang {i}").into())))))
}

#[test]
fn language_switcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Spanish$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Spanish$/i", app.screen().texts());
    app.press("text:/^Español$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lang 1").unwrap(), "missing {}; on screen: {:?}", "text:said:lang 1", app.screen().texts());
}
