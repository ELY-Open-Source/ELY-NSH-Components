//! 1821 OfflineRegion: generated from compose; renders and answers its checks.

use ely_travel::{offline_region};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(offline_region().regions(vec!["Lisbon".into()]).progress(vec![0.4]).states(vec![1]))))
}

#[test]
fn offline_region_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/lisbon/i").unwrap(), "missing {}; on screen: {:?}", "text:/lisbon/i", app.screen().texts());
}
