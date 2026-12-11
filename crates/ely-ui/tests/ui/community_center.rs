//! 2515 CommunityCenter: generated from compose; renders and answers its checks.

use ely_gov::{community_center};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_center().rooms(vec!["Hall".into(), "Studio".into()]).start("2026-12-07").bookings(vec![vec!["2".into(), "18:00".into(), "20:00".into(), "Choir".into(), "Mrs Gao".into()]]).on_room(move |i: &u32| said.set(format!("room {i}").into())))))
}

#[test]
fn community_center_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Choir$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Choir$/i", app.screen().texts());
    app.press("text:/^Studio$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:room 1").unwrap(), "missing {}; on screen: {:?}", "text:said:room 1", app.screen().texts());
}
