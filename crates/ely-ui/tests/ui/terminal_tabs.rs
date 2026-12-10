//! 1266 TerminalTabs: generated from compose; renders and answers its checks.

use ely_devtools::{terminal_tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(terminal_tabs().names(vec!["zsh".into(), "cargo".into()]).outputs(vec![vec!["ready".into()], vec!["Compiling ely".into()]]).prompt("$"))))
}

#[test]
fn terminal_tabs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:/Compiling ely/").unwrap(), "still shows {}; on screen: {:?}", "text:/Compiling ely/", app.screen().texts());
    app.press("text:CARGO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/Compiling ely/").unwrap(), "missing {}; on screen: {:?}", "text:/Compiling ely/", app.screen().texts());
}
