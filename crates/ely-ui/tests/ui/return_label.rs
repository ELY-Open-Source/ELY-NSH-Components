//! 0652 ReturnLabel: generated from compose; renders and answers its checks.

use ely_commerce::{return_label};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_label().code("RT-5521").carrier("POSTNORD").on_print(move || said.set("print".into()))))
}

#[test]
fn return_label_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRINT LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}
