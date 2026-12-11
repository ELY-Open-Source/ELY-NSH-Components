//! 2614 VersionDeploy: generated from compose; renders and answers its checks.

use ely_ai::{version_deploy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(version_deploy().versions(vec!["v12".into(), "v11".into()]).notes(vec!["".into(), "".into()]).stage(1).on_rollback(move || said.set("rollback".into())))))
}

#[test]
fn version_deploy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^v12$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^v12$/i", app.screen().texts());
    app.press("text:ROLLBACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rollback").unwrap(), "missing {}; on screen: {:?}", "text:said:rollback", app.screen().texts());
}
