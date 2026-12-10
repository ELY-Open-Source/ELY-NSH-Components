//! 2046 FanLeaderboard: generated from compose; renders and answers its checks.

use ely_media::{fan_leaderboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fan_leaderboard().names(vec!["Ana".into(), "Bo".into()]).points(vec![900, 400]).on_open(move |i: &u32| said.set(format!("fan {i}").into())))))
}

#[test]
fn fan_leaderboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fan 1").unwrap(), "missing {}; on screen: {:?}", "text:said:fan 1", app.screen().texts());
}
