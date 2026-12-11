//! 2618 EnvironmentVars: generated from compose; renders and answers its checks.

use ely_ai::{environment_vars};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(environment_vars().pairs(vec!["REGION=eu".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {}", v.len()).into())))))
}

#[test]
fn environment_vars_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE VARS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1", app.screen().texts());
}
