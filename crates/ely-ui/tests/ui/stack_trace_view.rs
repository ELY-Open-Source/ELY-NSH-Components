//! 1205 StackTraceView: generated from compose; renders and answers its checks.

use ely_devtools::{stack_trace_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(stack_trace_view().frames(vec!["render".into(), "lib_call".into()]).files(vec!["app.rs:10".into(), "lib.rs:5".into()]).app(vec![0]).sources(vec!["fn render()".into(), "fn lib_call()".into()]).lines(vec![1, 1]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[test]
fn stack_trace_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:LIB_CALL").unwrap(), "still shows {}; on screen: {:?}", "text:LIB_CALL", app.screen().texts());
    app.press("text:ALL FRAMES").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LIB_CALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:frame 1").unwrap(), "missing {}; on screen: {:?}", "text:said:frame 1", app.screen().texts());
}
