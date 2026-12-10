//! 1916 VoiceChannelList: generated from compose; renders and answers its checks.

use ely_social::{voice_channel_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_channel_list().rooms(vec!["Lounge".into()]).current(9).on_join(move |i: &u32| said.set(format!("join {i}").into())))))
}

#[test]
fn voice_channel_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:JOIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join 0").unwrap(), "missing {}; on screen: {:?}", "text:said:join 0", app.screen().texts());
}
