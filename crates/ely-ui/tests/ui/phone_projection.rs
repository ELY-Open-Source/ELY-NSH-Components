//! 1656 PhoneProjection: generated from compose; renders and answers its checks.

use ely_car::{phone_projection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(phone_projection().phones(vec!["Pixel".into()]).on_connect(move |i: &u32| said.set(format!("connect {i}").into())))))
}

#[test]
fn phone_projection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONNECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:connect 0").unwrap(), "missing {}; on screen: {:?}", "text:said:connect 0", app.screen().texts());
}
