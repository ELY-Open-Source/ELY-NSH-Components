//! 1400 ProgramMonitor: generated from compose; renders and answers its checks.

use ely_video::{program_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(program_monitor().name("Main edit").at(61.0).on_fit(move |i: &u32| said.set(format!("fit {i}").into())))))
}

#[test]
fn program_monitor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/00:01:01:00/").unwrap(), "missing {}; on screen: {:?}", "label:/00:01:01:00/", app.screen().texts());
    app.press("text:100%").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fit 2").unwrap(), "missing {}; on screen: {:?}", "text:said:fit 2", app.screen().texts());
}
