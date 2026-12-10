//! 1425 MediaBin: generated from compose; renders and answers its checks.

use ely_video::{media_bin};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_bin().path(vec!["Harbour".into()]).bins(vec!["Day 1".into()]).clips(vec![vec!["A001.mov".into(), "2400000".into(), "2026-11-02".into(), "ProRes".into()]]).on_import(move || said.set("import".into())))))
}

#[test]
fn media_bin_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/A001.mov/i").unwrap(), "missing {}; on screen: {:?}", "text:/A001.mov/i", app.screen().texts());
    app.press("text:IMPORT MEDIA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:import").unwrap(), "missing {}; on screen: {:?}", "text:said:import", app.screen().texts());
}
