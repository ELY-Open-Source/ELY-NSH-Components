//! 0603 RecentlyViewed: generated from compose; renders and answers its checks.

use ely_commerce::{recently_viewed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(recently_viewed().titles(vec!["LAMP".into(), "DESK".into()]).on_clear(move || said.set("clear".into()))))
}

#[test]
fn recently_viewed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
    assert!(!app.screen().matches("label:DESK").unwrap(), "still shows {}; on screen: {:?}", "label:DESK", app.screen().texts());
}
