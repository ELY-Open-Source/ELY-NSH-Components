//! 1580 ActionPicker: generated from compose; renders and answers its checks.

use ely_home::{action_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(action_picker().devices(vec!["Porch light".into()]).device("0").on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn action_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SET LEVEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 2").unwrap(), "missing {}; on screen: {:?}", "text:said:act 2", app.screen().texts());
}
