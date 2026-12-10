//! 1807 LocateMe: generated from compose; renders and answers its checks.

use ely_travel::{locate_me};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(locate_me().accuracy(12.0).on_locate(move || said.set("locate".into())))))
}

#[test]
fn locate_me_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Centre on my location/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:locate").unwrap(), "missing {}; on screen: {:?}", "text:said:locate", app.screen().texts());
}
