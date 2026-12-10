//! 1978 ChannelBanner: generated from compose; renders and answers its checks.

use ely_media::{channel_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_banner().name("Sky").on_tab(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn channel_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHORTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
}
