//! 1795 RoomSelector: generated from compose; renders and answers its checks.

use ely_travel::{room_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(room_selector().rooms(vec!["Double".into(), "Suite".into()]).prices(vec![120.0, 240.0]).on_reserve(move |i: &u32| said.set(format!("reserve {i}").into())))))
}

#[test]
fn room_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/suite/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RESERVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reserve 1").unwrap(), "missing {}; on screen: {:?}", "text:said:reserve 1", app.screen().texts());
}
