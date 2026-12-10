//! 1350 ReverbPanel: generated from compose; renders and answers its checks.

use ely_audio::{reverb_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reverb_panel().rooms(vec!["Plate".into(), "Hall".into()]).space(0.5).decay(0.4).predelay(20.0).mix(0.3).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[test]
fn reverb_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/hall/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:room 1").unwrap(), "missing {}; on screen: {:?}", "text:said:room 1", app.screen().texts());
}
