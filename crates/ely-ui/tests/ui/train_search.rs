//! 1798 TrainSearch: generated from compose; renders and answers its checks.

use ely_travel::{train_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(train_search().from("York").to("Leeds").on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[test]
fn train_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FIND TRAINS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:search York > Leeds").unwrap(), "missing {}; on screen: {:?}", "text:said:search York > Leeds", app.screen().texts());
}
