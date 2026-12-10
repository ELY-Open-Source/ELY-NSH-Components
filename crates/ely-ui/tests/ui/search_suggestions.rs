//! 0609 SearchSuggestions: generated from compose; renders and answers its checks.

use ely_commerce::{search_suggestions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(search_suggestions().terms(vec!["desk lamp".into(), "floor lamp".into()]).departments(vec!["LIGHTING".into(), "LIGHTING".into()]).on_pick(move |t: &String| said.set(format!("pick {t}").into()))))
}

#[test]
fn search_suggestions_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLOOR LAMP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick floor lamp").unwrap(), "missing {}; on screen: {:?}", "text:said:pick floor lamp", app.screen().texts());
}
