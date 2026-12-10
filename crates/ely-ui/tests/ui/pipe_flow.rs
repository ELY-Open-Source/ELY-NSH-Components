//! 2187 PipeFlow: generated from compose; renders and answers its checks.

use ely_industry::{pipe_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pipe_flow().name("L-12").rate(18.4).history(vec![17.0, 18.0, 18.4]).unit("m³/h").on_direction(move |i: &u32| said.set(format!("dir {i}").into())))))
}

#[test]
fn pipe_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:L-12").unwrap(), "missing {}; on screen: {:?}", "text:L-12", app.screen().texts());
    app.press("text:REVERSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dir 1").unwrap(), "missing {}; on screen: {:?}", "text:said:dir 1", app.screen().texts());
}
