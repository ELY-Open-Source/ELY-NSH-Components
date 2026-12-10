//! 1316 LfoSection: generated from compose; renders and answers its checks.

use ely_audio::{lfo_section};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lfo_section().shapes(vec!["Sine".into(), "Saw".into()]).values(vec![2.0, 0.5]).targets(vec!["Cutoff".into(), "Pitch".into()]).on_retrigger(move |v: &bool| said.set(format!("retrigger {v}").into())))))
}

#[test]
fn lfo_section_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RETRIGGER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:retrigger true").unwrap(), "missing {}; on screen: {:?}", "text:said:retrigger true", app.screen().texts());
}
