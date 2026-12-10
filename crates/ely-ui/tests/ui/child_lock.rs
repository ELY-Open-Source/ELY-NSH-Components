//! 1686 ChildLock: generated from compose; renders and answers its checks.

use ely_car::{child_lock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(child_lock().doors(vec![0]).on_windows(move |v: &bool| said.set(format!("windows {v}").into())))))
}

#[test]
fn child_lock_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Lock rear windows/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:windows true").unwrap(), "missing {}; on screen: {:?}", "text:said:windows true", app.screen().texts());
}
