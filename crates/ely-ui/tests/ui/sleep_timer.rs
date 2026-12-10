//! 1379 SleepTimer: generated from compose; renders and answers its checks.

use ely_audio::{sleep_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sleep_timer().left(12.0).total(30.0).on_set(move |m: &u32| said.set(format!("set {m}").into())))))
}

#[test]
fn sleep_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/12/").unwrap(), "missing {}; on screen: {:?}", "text:/12/", app.screen().texts());
    app.press("text:45M").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set 45").unwrap(), "missing {}; on screen: {:?}", "text:said:set 45", app.screen().texts());
}
