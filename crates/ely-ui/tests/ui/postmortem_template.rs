//! 1210 PostmortemTemplate: generated from compose; renders and answers its checks.

use ely_devtools::{postmortem_template};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(postmortem_template().value("# Summary").actions(vec!["Add alert".into()]).on_publish(move || said.set("publish".into())))))
}

#[test]
fn postmortem_template_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:publish").unwrap(), "missing {}; on screen: {:?}", "text:said:publish", app.screen().texts());
}
