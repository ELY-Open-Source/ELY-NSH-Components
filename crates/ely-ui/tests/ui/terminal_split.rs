//! 1267 TerminalSplit: generated from compose; renders and answers its checks.

use ely_devtools::{terminal_split};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terminal_split().titles(vec!["server".into(), "tests".into()]).first(vec!["listening on 8080".into()]).second(vec!["12 passed".into()]).prompt("$"))))
}

#[test]
fn terminal_split_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/listening on 8080/").unwrap(), "missing {}; on screen: {:?}", "text:/listening on 8080/", app.screen().texts());
    assert!(app.screen().matches("text:/12 passed/").unwrap(), "missing {}; on screen: {:?}", "text:/12 passed/", app.screen().texts());
    app.press("text:STACKED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/12 passed/").unwrap(), "missing {}; on screen: {:?}", "text:/12 passed/", app.screen().texts());
}
