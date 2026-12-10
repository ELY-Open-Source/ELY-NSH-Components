//! 1948 ScreenTimeLimit: generated from compose; renders and answers its checks.

use ely_social::{screen_time_limit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(screen_time_limit().today(30.0).limit(60.0).on_remind(move |v: &bool| said.set(format!("remind {v}").into())))))
}

#[test]
fn screen_time_limit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Break reminder").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remind false").unwrap(), "missing {}; on screen: {:?}", "text:said:remind false", app.screen().texts());
}
