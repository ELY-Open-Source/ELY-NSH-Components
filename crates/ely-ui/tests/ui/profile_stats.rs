//! 1882 ProfileStats: generated from compose; renders and answers its checks.

use ely_social::{profile_stats};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_stats().values(vec![12.0, 340.0, 180.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn profile_stats_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FOLLOWERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
