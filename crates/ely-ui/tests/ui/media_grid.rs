//! 1426 MediaGrid: generated from compose; renders and answers its checks.

use ely_video::{media_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_grid().names(vec!["Pier".into(), "Gulls".into()]).lengths(vec!["0:12".into(), "0:08".into()]).on_select(move |i: &u32| said.set(format!("clip {i}").into())))))
}

#[test]
fn media_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GULLS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clip 1").unwrap(), "missing {}; on screen: {:?}", "text:said:clip 1", app.screen().texts());
}
