//! 1323 KeyZoneMap: generated from compose; renders and answers its checks.

use ely_audio::{key_zone_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(key_zone_map().layers(vec!["Strings".into(), "Piano".into()]).ranges(vec![21.0, 59.0, 60.0, 108.0]))))
}

#[test]
fn key_zone_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/strings/i").unwrap(), "missing {}; on screen: {:?}", "text:/strings/i", app.screen().texts());
}
