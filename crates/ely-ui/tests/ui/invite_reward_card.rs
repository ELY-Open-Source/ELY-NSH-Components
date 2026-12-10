//! 0470 InviteRewardCard: generated from compose; renders and answers its checks.

use ely_finance::{invite_reward_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_reward_card().code("ELY-7Q2K").link("https://ely.example/i/7Q2K").on_share(move || said.set("share".into()))))
}

#[test]
fn invite_reward_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
