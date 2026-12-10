//! 1664 KaraokeMode: generated from compose; renders and answers its checks.

use ely_car::{karaoke_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(karaoke_mode().lyrics(vec!["Open road ahead".into()]).times(vec![0.0]).at(1.0).mics(vec![-12.0, -30.0]))))
}

#[test]
fn karaoke_mode_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/open road ahead/i").unwrap(), "missing {}; on screen: {:?}", "text:/open road ahead/i", app.screen().texts());
}
