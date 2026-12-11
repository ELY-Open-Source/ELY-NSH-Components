//! 2539 CodeOutputBlock: generated from compose; renders and answers its checks.

use ely_ai::{code_output_block};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(code_output_block().code("print(42)").file("main.py").output(vec!["INFO: 42".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn code_output_block_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
    assert!(app.screen().matches("text:/main\\.py/i").unwrap(), "missing {}; on screen: {:?}", "text:/main\\.py/i", app.screen().texts());
}
