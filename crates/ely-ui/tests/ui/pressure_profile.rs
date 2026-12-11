//! 2400 PressureProfile: generated from compose; renders and answers its checks.

use ely_energy::{pressure_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pressure_profile().posts(vec!["0".into()]).operating(vec![72.0]).allowed(vec![70.0]))))
}

#[test]
fn pressure_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/MAOP exceeded Over MAOP/i").unwrap(), "missing {}; on screen: {:?}", "label:/MAOP exceeded Over MAOP/i", app.screen().texts());
}
