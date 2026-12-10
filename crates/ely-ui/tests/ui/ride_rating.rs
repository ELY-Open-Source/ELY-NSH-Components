//! 1741 RideRating: generated from compose; renders and answers its checks.

use ely_travel::{ride_rating};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_rating().value(4).on_send(move |v: &Vec<String>| said.set(format!("send {}", v.len()).into())))))
}

#[test]
fn ride_rating_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT RATING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0", app.screen().texts());
}
