//! 1520 HomeOverview: generated from compose; renders and answers its checks.

use ely_home::{home_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(home_overview().name("Maple House").rooms(vec!["Kitchen".into()]).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[test]
fn home_overview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/kitchen/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:room 0").unwrap(), "missing {}; on screen: {:?}", "text:said:room 0", app.screen().texts());
}
