//! 1499 TallyLight: generated from compose; renders and answers its checks.

use ely_video::{tally_light};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tally_light().camera(3).state(2))))
}

#[test]
fn tally_light_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Program Live/i").unwrap(), "missing {}; on screen: {:?}", "label:/Program Live/i", app.screen().texts());
}
