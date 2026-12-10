//! 1306 VcaGroup: generated from compose; renders and answers its checks.

use ely_audio::{vca_group};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vca_group().name("Drums").members(vec!["Kick".into(), "Snare".into()]).trims(vec!["-3.0 dB".into(), "-6.0 dB".into()]).level(-2.0).on_spill(move || said.set("spill".into())))))
}

#[test]
fn vca_group_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-2.0").unwrap(), "missing {}; on screen: {:?}", "text:-2.0", app.screen().texts());
    app.press("text:SPILL VCA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:spill").unwrap(), "missing {}; on screen: {:?}", "text:said:spill", app.screen().texts());
}
