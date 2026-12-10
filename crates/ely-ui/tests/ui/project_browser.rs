//! 1291 ProjectBrowser: generated from compose; renders and answers its checks.

use ely_audio::{project_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(project_browser().path(vec!["Projects".into()]).rows(vec![vec!["Night Drive".into(), "2048".into(), "May 2".into(), "Project".into()]]).details(vec![vec!["124".into(), "3:40".into(), "A minor".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn project_browser_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/A minor/").unwrap(), "missing {}; on screen: {:?}", "text:/A minor/", app.screen().texts());
}
