//! 1873 StoryViewer: generated from compose; renders and answers its checks.

use ely_social::{story_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(story_viewer().open(true).author("Mara").images(vec!["a.png".into(), "b.png".into()]).on_seen(move |i: &u32| said.set(format!("seen {i}").into())))))
}

#[test]
fn story_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Next story").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seen 1").unwrap(), "missing {}; on screen: {:?}", "text:said:seen 1", app.screen().texts());
}
