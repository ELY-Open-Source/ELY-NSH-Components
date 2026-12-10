//! 1364 TransientShaper: generated from compose; renders and answers its checks.

use ely_audio::{transient_shaper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transient_shaper().peaks(vec![1.0, 0.4, 0.1]).duration(0.5).attack(30.0).sustain(-20.0))))
}

#[test]
fn transient_shaper_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+30/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+30/", app.screen().texts());
}
