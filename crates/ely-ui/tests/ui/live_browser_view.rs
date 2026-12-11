//! 2556 LiveBrowserView: generated from compose; renders and answers its checks.

use ely_ai::{live_browser_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_browser_view().url("rail.example/fares").action("Filling the form").on_take_over(move || said.set("take".into())))))
}

#[test]
fn live_browser_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:rail.example/fares").unwrap(), "missing {}; on screen: {:?}", "text:rail.example/fares", app.screen().texts());
    app.press("text:TAKE CONTROL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take").unwrap(), "missing {}; on screen: {:?}", "text:said:take", app.screen().texts());
}
