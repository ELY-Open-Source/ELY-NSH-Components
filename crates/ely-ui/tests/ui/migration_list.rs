//! 1228 MigrationList: generated from compose; renders and answers its checks.

use ely_devtools::{migration_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(migration_list().versions(vec!["001".into(), "002".into()]).names(vec!["init".into(), "add_index".into()]).applied(vec!["1 Dec".into(), "".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn migration_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN PENDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
}
