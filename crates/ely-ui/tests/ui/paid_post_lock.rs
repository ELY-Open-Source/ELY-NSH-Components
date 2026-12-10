//! 2037 PaidPostLock: generated from compose; renders and answers its checks.

use ely_media::{paid_post_lock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(paid_post_lock().title("Notes").price("$3").on_unlock(move || said.set("unlock".into())))))
}

#[test]
fn paid_post_lock_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNLOCK POST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:unlock").unwrap(), "missing {}; on screen: {:?}", "text:said:unlock", app.screen().texts());
}
