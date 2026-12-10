//! 2143 RankProgress: generated from compose; renders and answers its checks.

use ely_game::{rank_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rank_progress().points(60.0).change(18.0).next("Gold II").results(vec![1, 0]))))
}

#[test]
fn rank_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Gold II/").unwrap(), "missing {}; on screen: {:?}", "label:/Gold II/", app.screen().texts());
    assert!(app.screen().matches("text:WIN").unwrap(), "missing {}; on screen: {:?}", "text:WIN", app.screen().texts());
}
