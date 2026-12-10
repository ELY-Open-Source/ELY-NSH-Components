//! 2157 BattlePassTrack: generated from compose; renders and answers its checks.

use ely_game::{BattlePassTrackEvent, battle_pass_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(battle_pass_track().free(vec!["Coins".into()]).paid(vec!["Cape".into()]).level(1).premium(true).on_claim(move |e: &BattlePassTrackEvent| if let BattlePassTrackEvent::Claim(l, t) = e { said.set(format!("claim {l} {t}").into()) }))))
}

#[test]
fn battle_pass_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CAPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:claim 0 1", app.screen().texts());
}
