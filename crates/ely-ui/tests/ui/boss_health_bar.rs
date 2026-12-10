//! 2084 BossHealthBar: generated from compose; renders and answers its checks.

use ely_game::{boss_health_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(boss_health_bar().boss("Warden").value(40.0).phases(3))))
}

#[test]
fn boss_health_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Warden").unwrap(), "missing {}; on screen: {:?}", "label:Warden", app.screen().texts());
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
}
