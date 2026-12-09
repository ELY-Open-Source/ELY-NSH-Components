//! 0285 StatusBar: the message and readouts show; a pressed readout reports its index.

use ely_base::status_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            status_bar()
                .label("status")
                .items(vec!["mode".into(), "sync".into()])
                .values(vec!["precision".into(), "locked".into()])
                .message("slot saved")
                .on_select(move |i: &u32| said.set(format!("select {i}"))),
        )
}

#[test]
fn readouts_report_their_index() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("slot saved"), "{:?}", app.screen().texts());
    assert!(app.shows("locked"), "{:?}", app.screen().texts());
    app.press("label:sync locked").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
}
