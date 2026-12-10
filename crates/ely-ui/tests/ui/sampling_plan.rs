//! 2246 SamplingPlan: generated from compose; renders and answers its checks.

use ely_industry::{sampling_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sampling_plan().lot(1200).sample(80).accept(2).reject(3).level(1).on_level(move |i: &u32| said.set(format!("level {i}").into())))))
}

#[test]
fn sampling_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1200/").unwrap(), "missing {}; on screen: {:?}", "text:/1200/", app.screen().texts());
    app.press("text:III").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:level 2").unwrap(), "missing {}; on screen: {:?}", "text:said:level 2", app.screen().texts());
}
