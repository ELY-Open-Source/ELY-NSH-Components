//! 1709 EfficiencyTips: generated from compose; renders and answers its checks.

use ely_car::{efficiency_tips};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(efficiency_tips().on_done(move || said.set("done".into())))))
}

#[test]
fn efficiency_tips_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done").unwrap(), "missing {}; on screen: {:?}", "text:said:done", app.screen().texts());
}
