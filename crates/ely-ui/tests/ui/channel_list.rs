//! 1903 ChannelList: generated from compose; renders and answers its checks.

use ely_social::{channel_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_list().categories(vec!["Text".into()]).channels(vec!["general".into()]).members(vec![0]).on_create(move || said.set("create".into())))))
}

#[test]
fn channel_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEW CHANNEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create").unwrap(), "missing {}; on screen: {:?}", "text:said:create", app.screen().texts());
}
