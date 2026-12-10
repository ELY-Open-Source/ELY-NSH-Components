//! 1517 FridgePanel: generated from compose; renders and answers its checks.

use ely_home::{fridge_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fridge_panel().fridge(4.0).freezer(-18.0).on_fast(move |v: &bool| said.set(format!("fast {v}").into())))))
}

#[test]
fn fridge_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAST COOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fast true").unwrap(), "missing {}; on screen: {:?}", "text:said:fast true", app.screen().texts());
}
