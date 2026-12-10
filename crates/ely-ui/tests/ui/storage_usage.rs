//! 1438 StorageUsage: generated from compose; renders and answers its checks.

use ely_video::{storage_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(storage_usage().free("1.2 TB").kinds(vec!["Media".into(), "Cache".into()]).sizes(vec![3200.0, 400.0]))))
}

#[test]
fn storage_usage_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.2 TB").unwrap(), "missing {}; on screen: {:?}", "text:1.2 TB", app.screen().texts());
}
