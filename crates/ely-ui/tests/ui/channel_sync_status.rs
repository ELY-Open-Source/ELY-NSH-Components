//! 0699 ChannelSyncStatus: generated from compose; renders and answers its checks.

use ely_commerce::{channel_sync_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(channel_sync_status().channels(vec!["MARKETPLACE".into()]).states(vec![2]).times(vec![0.0]).errors(vec!["TOKEN EXPIRED".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[test]
fn channel_sync_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TOKEN EXPIRED").unwrap(), "missing {}; on screen: {:?}", "text:TOKEN EXPIRED", app.screen().texts());
    app.press("text:SYNC NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync 0").unwrap(), "missing {}; on screen: {:?}", "text:said:sync 0", app.screen().texts());
}
