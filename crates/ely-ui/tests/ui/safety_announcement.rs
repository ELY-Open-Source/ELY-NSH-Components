//! 2506 SafetyAnnouncement: generated from compose; renders and answers its checks.

use ely_gov::{safety_announcement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_announcement().title("Phone scam warning").body("Police never ask for transfers.").issued("Dec 9").earlier(vec!["Ice on bridges".into()]).dates(vec!["Dec 2".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn safety_announcement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Phone scam warning$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Phone scam warning$/i", app.screen().texts());
    app.press("text:/^Ice on bridges$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
