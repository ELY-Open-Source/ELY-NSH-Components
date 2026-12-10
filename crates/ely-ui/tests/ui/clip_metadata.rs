//! 1427 ClipMetadata: generated from compose; renders and answers its checks.

use ely_video::{clip_metadata};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(clip_metadata().fields(vec!["Scene".into(), "Lens".into()]).groups(vec![0, 1]).values(vec!["12A".into(), "35 mm".into()]))))
}

#[test]
fn clip_metadata_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Scene/").unwrap(), "missing {}; on screen: {:?}", "label:/Scene/", app.screen().texts());
}
