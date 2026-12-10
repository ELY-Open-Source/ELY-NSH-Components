//! 2258 ControlPlan: generated from compose; renders and answers its checks.

use ely_industry::{control_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(control_plan().part("Bracket B-12").rows(vec![vec!["Length".into(), "120 ± 0.2".into(), "Caliper".into(), "1/50".into(), "Quarantine".into()]]).phase(2).on_phase(move |i: &u32| said.set(format!("phase {i}").into())))))
}

#[test]
fn control_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Quarantine").unwrap(), "missing {}; on screen: {:?}", "text:Quarantine", app.screen().texts());
    app.press("text:PROTOTYPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:phase 0").unwrap(), "missing {}; on screen: {:?}", "text:said:phase 0", app.screen().texts());
}
