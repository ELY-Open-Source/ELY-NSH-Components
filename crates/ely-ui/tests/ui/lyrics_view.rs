//! 1370 LyricsView: generated from compose; renders and answers its checks.

use ely_audio::{lyrics_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lyrics_view().lines(vec!["First light".into(), "On the water".into()]).times(vec![0.0, 4.5]).at(1.0).on_seek(move |s: &f64| said.set(format!("seek {s}").into())))))
}

#[test]
fn lyrics_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ON THE WATER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seek 4.5").unwrap(), "missing {}; on screen: {:?}", "text:said:seek 4.5", app.screen().texts());
}
