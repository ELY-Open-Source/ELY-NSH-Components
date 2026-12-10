//! 1660 PassengerScreen: generated from compose; renders and answers its checks.

use ely_car::{passenger_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(passenger_screen().title("Nature film").on_privacy(move |v: &bool| said.set(format!("privacy {v}").into())))))
}

#[test]
fn passenger_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Privacy filter/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:privacy true").unwrap(), "missing {}; on screen: {:?}", "text:said:privacy true", app.screen().texts());
}
