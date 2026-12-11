//! 2333 YawPitchStatus: generated from compose; renders and answers its checks.

use ely_energy::{yaw_pitch_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(yaw_pitch_status().yaw(250.0).wind(232.0).pitch(vec![4.0, 4.1, 3.9]))))
}

#[test]
fn yaw_pitch_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Yaw misalignment Misaligned/i").unwrap(), "missing {}; on screen: {:?}", "label:/Yaw misalignment Misaligned/i", app.screen().texts());
}
