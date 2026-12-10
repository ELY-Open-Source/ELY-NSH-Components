//! 0621 NoResultsSuggest: generated from compose; renders and answers its checks.

use ely_commerce::{no_results_suggest};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(no_results_suggest().query("lmap").spelling("lamp").popular(vec!["LIGHTING".into()]).on_spelling(move || said.set("meant".into()))))
}

#[test]
fn no_results_suggest_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:lamp").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:meant").unwrap(), "missing {}; on screen: {:?}", "text:said:meant", app.screen().texts());
}
