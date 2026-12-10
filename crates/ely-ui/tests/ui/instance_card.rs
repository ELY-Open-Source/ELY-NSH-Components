//! 1237 InstanceCard: generated from compose; renders and answers its checks.

use ely_devtools::{instance_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(instance_card().name("web-1").machine("e2-small").region("eu-west").cpu(vec![20.0, 42.0]).usage(vec![61.0, 30.0]).on_connect(move || said.set("connect".into())))))
}

#[test]
fn instance_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:42%").unwrap(), "missing {}; on screen: {:?}", "text:42%", app.screen().texts());
    app.press("text:SSH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect").unwrap(), "missing {}; on screen: {:?}", "text:said:connect", app.screen().texts());
}
