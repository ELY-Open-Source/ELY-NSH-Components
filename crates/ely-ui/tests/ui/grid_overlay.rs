//! 1453 GridOverlay: generated from compose; renders and answers its checks.

use ely_video::{grid_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_overlay().grids(vec!["Thirds".into(), "Square".into()]).on_horizon(move |v: &bool| said.set(format!("horizon {v}").into())))))
}

#[test]
fn grid_overlay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HORIZON LINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:horizon true").unwrap(), "missing {}; on screen: {:?}", "text:said:horizon true", app.screen().texts());
}
