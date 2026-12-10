//! 1257 ProblemsPanel: generated from compose; renders and answers its checks.

use ely_devtools::{problems_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(problems_panel().files(vec!["main.rs".into()]).owners(vec![0, 0]).levels(vec![0, 1]).messages(vec!["mismatched types".into(), "unused variable".into()]).lines(vec![4, 9]))))
}

#[test]
fn problems_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/mismatched types/").unwrap(), "missing {}; on screen: {:?}", "text:/mismatched types/", app.screen().texts());
    app.press("text:WARNINGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:/mismatched types/").unwrap(), "still shows {}; on screen: {:?}", "text:/mismatched types/", app.screen().texts());
}
