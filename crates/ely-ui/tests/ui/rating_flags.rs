//! 1433 RatingFlags: generated from compose; renders and answers its checks.

use ely_video::{rating_flags};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rating_flags().stars(3).on_flag(move |i: &u32| said.set(format!("flag {i}").into())))))
}

#[test]
fn rating_flags_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REJECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flag 2").unwrap(), "missing {}; on screen: {:?}", "text:said:flag 2", app.screen().texts());
}
