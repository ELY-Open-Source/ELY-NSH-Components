//! 1537 WallPanelView: generated from compose; renders and answers its checks.

use ely_home::{wall_panel_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wall_panel_view().time(25200).scenes(vec!["Leave".into()]).on_scene(move |i: &u32| said.set(format!("scene {i}").into())))))
}

#[test]
fn wall_panel_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scene 0").unwrap(), "missing {}; on screen: {:?}", "text:said:scene 0", app.screen().texts());
}
