//! 2535 ModelSwitcher: generated from compose; renders and answers its checks.

use ely_ai::{model_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_switcher().models(vec!["Atlas".into(), "Atlas Mini".into()]).contexts(vec!["200K".into(), "64K".into()]).speeds(vec!["Fast".into(), "Fastest".into()]).prices(vec!["$3".into(), "$0.4".into()]).value(1))))
}

#[test]
fn model_switcher_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:64K").unwrap(), "missing {}; on screen: {:?}", "text:64K", app.screen().texts());
    assert!(app.screen().matches("text:/Atlas Mini/i").unwrap(), "missing {}; on screen: {:?}", "text:/Atlas Mini/i", app.screen().texts());
}
