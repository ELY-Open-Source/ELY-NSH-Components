//! 2211 VibrationSpectrum: generated from compose; renders and answers its checks.

use ely_industry::{vibration_spectrum};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vibration_spectrum().name("M-7 DE").values(vec![0.2, 0.8, 0.3]).bands(vec!["1x".into(), "2x".into(), "3x".into()]).overall(7.4).limit(7.1))))
}

#[test]
fn vibration_spectrum_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:M-7 DE").unwrap(), "missing {}; on screen: {:?}", "text:M-7 DE", app.screen().texts());
    assert!(app.screen().matches("label:/Trip limit Over limit/").unwrap(), "missing {}; on screen: {:?}", "label:/Trip limit Over limit/", app.screen().texts());
}
