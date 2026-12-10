//! 2142 RankBadge: generated from compose; renders and answers its checks.

use ely_game::{rank_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rank_badge().tier(3).division(2))))
}

#[test]
fn rank_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Gold/").unwrap(), "missing {}; on screen: {:?}", "label:/Gold/", app.screen().texts());
}
