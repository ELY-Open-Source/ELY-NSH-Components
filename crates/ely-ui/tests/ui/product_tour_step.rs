//! 1058 ProductTourStep: generated from compose; renders and answers its checks.

use ely_saas::{product_tour_step};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_tour_step().targets(vec!["Search".into(), "Inbox".into()]).titles(vec!["Find".into(), "Read".into()]).bodies(vec!["Look up".into(), "Mail".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into()))))
}

#[test]
fn product_tour_step_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}
