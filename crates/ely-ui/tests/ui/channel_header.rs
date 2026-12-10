//! 1904 ChannelHeader: generated from compose; renders and answers its checks.

use ely_social::{channel_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_header().name("general").topic("Say hi").members(40).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[test]
fn channel_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Search").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tool 3").unwrap(), "missing {}; on screen: {:?}", "text:said:tool 3", app.screen().texts());
}
