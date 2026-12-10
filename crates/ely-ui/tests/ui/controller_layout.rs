//! 2099 ControllerLayout: generated from compose; renders and answers its checks.

use ely_game::{controller_layout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(controller_layout().schemes(vec!["Default".into(), "Swap".into()]).actions(vec![vec!["Jump".into()], vec!["Dodge".into()]]).on_scheme(move |i: &u32| said.set(format!("scheme {i}").into())))))
}

#[test]
fn controller_layout_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SWAP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scheme 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scheme 1", app.screen().texts());
    assert!(app.screen().matches("text:Dodge").unwrap(), "missing {}; on screen: {:?}", "text:Dodge", app.screen().texts());
}
