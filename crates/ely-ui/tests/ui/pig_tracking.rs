//! 2404 PigTracking: generated from compose; renders and answers its checks.

use ely_energy::{pig_tracking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pig_tracking().position(42.0).length(120.0).marks(vec![0.0, 60.0]).names(vec!["Launcher".into(), "MLV-3".into()]))))
}

#[test]
fn pig_tracking_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Pipeline run distance/i").unwrap(), "missing {}; on screen: {:?}", "label:/Pipeline run distance/i", app.screen().texts());
}
