//! 0232 VideoPlayer: the full-screen key lifts the picture into an overlay and its twin brings it back; the play key reports.

use ely_nsh_base::video_player;
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            video_player()
                .src("bench.mp4")
                .title("bench")
                .labels(names("play pause back fwd set rail mute unmute full leave capon capoff wait"))
                .cues(names("one two"))
                .times(vec![0.0, 4.0])
                .on_play(move |p: &bool| said.set(format!("play {p}")))
                .on_fullscreen(move |f: &bool| said.set(format!("full {f}"))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn full_screen_goes_and_comes_back() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("one"), "{:?}", app.screen().texts());
    app.press("label:play").unwrap();
    assert!(app.shows("said:play true"));
    app.press("label:full").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:full true"));
    app.press("label:leave").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:full false"), "{:?}", app.screen().texts());
}
