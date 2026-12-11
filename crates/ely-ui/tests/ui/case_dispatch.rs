//! 2437 CaseDispatch: generated from compose; renders and answers its checks.

use ely_gov::{case_dispatch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_dispatch().cases(vec!["Blocked drain".into(), "Fallen tree".into()]).places(vec!["Elm Rd".into(), "Park Ave".into()]).details(vec![vec!["Drainage".into()], vec!["Greenery".into()]]).teams(vec!["Crew 3".into()]))))
}

#[test]
fn case_dispatch_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Fallen tree$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Greenery$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Greenery$/i", app.screen().texts());
    assert!(app.screen().matches("text:DISPATCH TEAM").unwrap(), "missing {}; on screen: {:?}", "text:DISPATCH TEAM", app.screen().texts());
}
