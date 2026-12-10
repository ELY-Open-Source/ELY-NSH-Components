//! 1399 SourceMonitor: generated from compose; renders and answers its checks.

use ely_video::{source_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(source_monitor().name("Pier wide").duration(20.0).points(vec![2.0, 8.0]).on_edit(move |k: &u32| said.set(format!("edit {k}").into())))))
}

#[test]
fn source_monitor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/pier wide/i").unwrap(), "missing {}; on screen: {:?}", "text:/pier wide/i", app.screen().texts());
    app.press("text:OVERWRITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit 1").unwrap(), "missing {}; on screen: {:?}", "text:said:edit 1", app.screen().texts());
}
