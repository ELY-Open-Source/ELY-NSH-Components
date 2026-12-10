//! 1326 ChordGenerator: generated from compose; renders and answers its checks.

use ely_audio::{chord_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chord_generator().keys(vec!["C major".into()]).chords(vec!["C".into(), "Am".into(), "F".into(), "G".into()]).notes(vec!["C E G".into(), "A C E".into(), "F A C".into(), "G B D".into()]).on_voicing(move |i: &u32| said.set(format!("voicing {i}").into())))))
}

#[test]
fn chord_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:voicing 1").unwrap(), "missing {}; on screen: {:?}", "text:said:voicing 1", app.screen().texts());
}
