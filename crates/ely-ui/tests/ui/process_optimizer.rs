//! 2290 ProcessOptimizer: generated from compose; renders and answers its checks.

use ely_industry::{process_optimizer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(process_optimizer().settings(vec!["Reflux ratio".into()]).values(vec![vec!["2.4".into(), "2.1".into()]]).saving("310 kW").on_apply(move || said.set("apply".into())))))
}

#[test]
fn process_optimizer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/310 kW/").unwrap(), "missing {}; on screen: {:?}", "text:/310 kW/", app.screen().texts());
    app.press("text:APPLY SETPOINTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}
