//! 2386 RebatesFinder: generated from compose; renders and answers its checks.

use ely_energy::{rebates_finder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rebates_finder().rebates(vec!["Heat pump rebate".into()]).amounts(vec!["$1,500".into()]).kinds(vec![0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn rebates_finder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$1,500").unwrap(), "missing {}; on screen: {:?}", "text:$1,500", app.screen().texts());
    app.press("text:/^Heat pump rebate$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
