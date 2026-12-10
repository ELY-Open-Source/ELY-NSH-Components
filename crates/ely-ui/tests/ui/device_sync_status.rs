//! 0925 DeviceSyncStatus: generated from compose; renders and answers its checks.

use ely_medical::{device_sync_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(device_sync_status().devices(vec!["WATCH".into(), "SCALE".into()]).battery(vec![0.8, 0.4]).signal(vec![3, 2]).last(vec!["09:12".into(), "07:40".into()]).on_sync(move |i: &u32| said.set(format!("sync {i}").into()))))
}

#[test]
fn device_sync_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCALE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SYNC NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sync 1", app.screen().texts());
}
