//! 1297 MuteSoloBar: generated from compose; renders and answers its checks.

use ely_audio::{mute_solo_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mute_solo_bar().channels(vec!["Kick".into(), "Bass".into()]).muted(vec![1]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn mute_solo_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLEAR ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
