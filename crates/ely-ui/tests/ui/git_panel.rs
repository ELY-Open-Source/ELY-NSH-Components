//! 1261 GitPanel: generated from compose; renders and answers its checks.

use ely_devtools::{git_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(git_panel().branch("main").files(vec!["a.rs".into(), "b.rs".into()]).statuses(vec!["M".into(), "A".into()]).staged(vec!["a.rs".into()]).on_commit(move |e: &ely_devtools::GitPanelEvent| { let ely_devtools::GitPanelEvent::Commit(k, _, f) = e; said.set(format!("commit {k} {}", f.join(",")).into()) }))))
}

#[test]
fn git_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/A b.rs$/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:COMMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:commit 0 a.rs,b.rs").unwrap(), "missing {}; on screen: {:?}", "text:said:commit 0 a.rs,b.rs", app.screen().texts());
}
