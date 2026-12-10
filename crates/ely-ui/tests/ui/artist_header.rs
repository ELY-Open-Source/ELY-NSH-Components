//! 1373 ArtistHeader: generated from compose; renders and answers its checks.

use ely_audio::{artist_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(artist_header().name("Halden").listeners(48210).on_follow(move |v: &bool| said.set(format!("follow {v}").into())))))
}

#[test]
fn artist_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/48210/").unwrap(), "missing {}; on screen: {:?}", "text:/48210/", app.screen().texts());
    app.press("text:FOLLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:follow true").unwrap(), "missing {}; on screen: {:?}", "text:said:follow true", app.screen().texts());
}
