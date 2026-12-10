//! 1850 FileMessage: generated from compose; renders and answers its checks.

use ely_social::{file_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(file_message().name("brief.pdf").kind("PDF").bytes(240000.0).progress(1.0).on_download(move || said.set("download".into())))))
}

#[test]
fn file_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Download/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
