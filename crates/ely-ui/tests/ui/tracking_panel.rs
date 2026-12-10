//! 1415 TrackingPanel: generated from compose; renders and answers its checks.

use ely_video::{tracking_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tracking_panel().progress(40.0).on_track(move |k: &u32| said.set(format!("track {k}").into())))))
}

#[test]
fn tracking_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TO END").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track 3").unwrap(), "missing {}; on screen: {:?}", "text:said:track 3", app.screen().texts());
}
