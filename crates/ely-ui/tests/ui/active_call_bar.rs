//! 1921 ActiveCallBar: generated from compose; renders and answers its checks.

use ely_social::{active_call_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(active_call_bar().name("Mara").seconds(192).on_end(move || said.set("end".into())))))
}

#[test]
fn active_call_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:03:12").unwrap(), "missing {}; on screen: {:?}", "text:03:12", app.screen().texts());
    app.press("label:End call").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}
