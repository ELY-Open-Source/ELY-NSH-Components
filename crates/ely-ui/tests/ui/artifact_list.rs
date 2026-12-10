//! 1183 ArtifactList: generated from compose; renders and answers its checks.

use ely_devtools::{artifact_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(artifact_list().files(vec!["app.zip".into()]).sizes(vec![2048.0]).ages(vec!["2h".into()]).days(30).on_all(move || said.set("all".into())))))
}

#[test]
fn artifact_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DOWNLOAD ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}
