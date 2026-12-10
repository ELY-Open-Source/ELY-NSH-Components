//! 2004 ClipShare: generated from compose; renders and answers its checks.

use ely_media::{clip_share};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_share().length(600.0).link("ely.to/c").on_share(move |i: &u32| said.set(format!("share {i}").into())))))
}

#[test]
fn clip_share_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE CLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:EMAIL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share 1").unwrap(), "missing {}; on screen: {:?}", "text:said:share 1", app.screen().texts());
}
