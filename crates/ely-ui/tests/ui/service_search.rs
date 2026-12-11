//! 2414 ServiceSearch: generated from compose; renders and answers its checks.

use ely_gov::{service_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_search().services(vec!["Renew a passport".into(), "Register a birth".into()]).departments(vec!["Exit and Entry".into(), "Civil Affairs".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn service_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Exit and Entry$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Exit and Entry$/i", app.screen().texts());
    app.press("text:/^Register a birth$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
