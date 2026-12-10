//! 2031 CrossPostTargets: generated from compose; renders and answers its checks.

use ely_media::{cross_post_targets};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cross_post_targets().networks(vec!["Reel".into(), "Tube".into()]).on_change(move |v: &Vec<String>| said.set(format!("on {}", v.len()).into())))))
}

#[test]
fn cross_post_targets_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TUBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on 1").unwrap(), "missing {}; on screen: {:?}", "text:said:on 1", app.screen().texts());
}
