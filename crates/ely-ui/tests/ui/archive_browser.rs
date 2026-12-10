//! 1440 ArchiveBrowser: generated from compose; renders and answers its checks.

use ely_video::{archive_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(archive_browser().month("2026-11").projects(vec![vec!["Harbour doc".into(), "Nov 4".into(), "2.4 TB".into()]]).on_restore(move || said.set("restore".into())))))
}

#[test]
fn archive_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/harbour doc/i").unwrap(), "missing {}; on screen: {:?}", "text:/harbour doc/i", app.screen().texts());
    app.press("text:RESTORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:restore").unwrap(), "missing {}; on screen: {:?}", "text:said:restore", app.screen().texts());
}
