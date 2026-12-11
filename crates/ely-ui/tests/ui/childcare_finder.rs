//! 2517 ChildcareFinder: generated from compose; renders and answers its checks.

use ely_gov::{childcare_finder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(childcare_finder().centres(vec!["Little Oaks".into()]).lines(vec!["1-3 yrs, 07:30-18:00, 4 free".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn childcare_finder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Little Oaks$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
