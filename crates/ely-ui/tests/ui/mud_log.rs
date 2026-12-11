//! 2398 MudLog: generated from compose; renders and answers its checks.

use ely_energy::{mud_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mud_log().intervals(vec![vec!["2410–2420".into(), "Sandstone".into(), "84".into(), "Fluor.".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn mud_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Sandstone").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
