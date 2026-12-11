//! 2328 CurtailmentLog: generated from compose; renders and answers its checks.

use ely_energy::{curtailment_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(curtailment_log().times(vec!["12-04 13:10".into()]).durations(vec!["45 min".into()]).lost(vec![18.4]).reasons(vec!["Grid limit".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn curtailment_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:18.4").unwrap(), "missing {}; on screen: {:?}", "text:18.4", app.screen().texts());
    app.press("text:Grid limit").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
