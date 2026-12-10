//! 1713 FindMyCar: generated from compose; renders and answers its checks.

use ely_car::{find_my_car};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(find_my_car().details(vec!["Level 2".into()]).on_signal(move |i: &u32| said.set(format!("signal {i}").into())))))
}

#[test]
fn find_my_car_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SOUND HORN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:signal 1").unwrap(), "missing {}; on screen: {:?}", "text:said:signal 1", app.screen().texts());
}
