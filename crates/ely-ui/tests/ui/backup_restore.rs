//! 1233 BackupRestore: generated from compose; renders and answers its checks.

use ely_devtools::{backup_restore};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(backup_restore().names(vec!["nightly-1".into(), "nightly-2".into()]).times(vec!["1 Dec".into(), "2 Dec".into()]).sizes(vec!["2 GB".into(), "2 GB".into()]).schedule("02:00").on_restore(move |i: &u32| said.set(format!("restore {i}").into())))))
}

#[test]
fn backup_restore_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/nightly-1/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RESTORE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:restore 0").unwrap(), "missing {}; on screen: {:?}", "text:said:restore 0", app.screen().texts());
}
