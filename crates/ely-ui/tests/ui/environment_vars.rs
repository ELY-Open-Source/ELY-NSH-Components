//! 2618 EnvironmentVars: generated from compose; renders and answers its checks.

use ely_ai::{environment_vars};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let pairs = signal(vec![SharedString::from("REGION=eu")]); view().child(ely_base::button().label("swap").on_press(move || pairs.set(vec!["REGION=us".into(), "TIER=gold".into()]))).child(scroll().h(px(1600.0)).child(environment_vars().pairs(pairs).on_save(move |v: &Vec<String>| said.set(format!("save {}", v.join(" ")).into())))) }))
}

#[test]
fn environment_vars_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE VARS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save REGION=eu").unwrap(), "missing {}; on screen: {:?}", "text:said:save REGION=eu", app.screen().texts());
    app.press("text:SWAP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE VARS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save REGION=us TIER=gold").unwrap(), "missing {}; on screen: {:?}", "text:said:save REGION=us TIER=gold", app.screen().texts());
}
