//! 1283 GridSnapControl: generated from compose; renders and answers its checks.

use ely_audio::{grid_snap_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(grid_snap_control().grids(vec!["1/4".into(), "1/8".into()]).on_feel(move |i: &u32| said.set(format!("feel {i}").into())))))
}

#[test]
fn grid_snap_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TRIPLET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:feel 1").unwrap(), "missing {}; on screen: {:?}", "text:said:feel 1", app.screen().texts());
}
