//! 0585 BranchLocator: generated from compose; renders and answers its checks.

use ely_banking::{branch_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(branch_locator().names(vec!["HARBOR".into(), "MILL".into()]).details(vec![vec!["1 HARBOR ST".into()], vec!["9 MILL RD".into()]])
    .on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn branch_locator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MILL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:9 MILL RD").unwrap(), "missing {}; on screen: {:?}", "text:9 MILL RD", app.screen().texts());
    app.press("text:DIRECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 1").unwrap(), "missing {}; on screen: {:?}", "text:said:go 1", app.screen().texts());
}
