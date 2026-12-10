//! 1264 VariablesInspector: generated from compose; renders and answers its checks.

use ely_devtools::{variables_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(variables_inspector().frame("main").sections(vec!["Locals".into()]).counts(vec![2]).names(vec!["count".into(), "name".into()]).values(vec!["3".into(), "\"ada\"".into()]))))
}

#[test]
fn variables_inspector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\"ada\"/").unwrap(), "missing {}; on screen: {:?}", "text:/\"ada\"/", app.screen().texts());
}
