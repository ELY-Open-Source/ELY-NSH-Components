//! 0805 ClaimTracker: generated from compose; renders and answers its checks.

use ely_logistics::{claim_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_tracker().claim("CLM-118").stage(1).values(vec!["640 EUR".into(), "-".into(), "-".into()]).messages(vec!["PHOTOS RECEIVED".into()]).senders(vec!["NORDPOST · DEC 3".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn claim_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PHOTOS RECEIVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
