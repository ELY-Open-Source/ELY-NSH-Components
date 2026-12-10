//! 0600 ReviewList: generated from compose; renders and answers its checks.

use ely_commerce::{review_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_list().authors(vec!["ANA".into(), "BO".into()]).texts(vec!["OK".into(), "GREAT".into()]).stars(vec![3, 5]).dates(vec!["APR 2".into(), "APR 1".into()]).on_sort(move |i: &u32| said.set(format!("sort {i}").into()))))
}

#[test]
fn review_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ANA").unwrap(), "missing {}; on screen: {:?}", "text:ANA", app.screen().texts());
    app.press("text:HIGHEST RATED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sort 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sort 1", app.screen().texts());
}
