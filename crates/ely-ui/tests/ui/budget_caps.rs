//! 2623 BudgetCaps: generated from compose; renders and answers its checks.

use ely_ai::{budget_caps};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(budget_caps().teams(vec!["Support".into()]).used(vec![1200.0]).caps(vec![1000.0]).on_save(move || said.set("save".into())))))
}

#[test]
fn budget_caps_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Budget status Over cap/i").unwrap(), "missing {}; on screen: {:?}", "label:/Budget status Over cap/i", app.screen().texts());
    app.press("text:SAVE CAPS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}
