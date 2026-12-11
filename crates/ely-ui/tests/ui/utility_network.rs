//! 2448 UtilityNetwork: generated from compose; renders and answers its checks.

use ely_gov::{utility_network};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(utility_network().rows(vec![vec!["Water".into()], vec!["Main W-12".into()]]).depths(vec![0, 1]).leaks(2).on_select(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn utility_network_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Main W-12$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Main W-12$/i", app.screen().texts());
    app.press("text:/^Water$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:line 0").unwrap(), "missing {}; on screen: {:?}", "text:said:line 0", app.screen().texts());
}
