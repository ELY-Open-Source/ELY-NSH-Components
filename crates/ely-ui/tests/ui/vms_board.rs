//! 2475 VmsBoard: generated from compose; renders and answers its checks.

use ely_gov::{VmsBoardEvent, vms_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vms_board().signs(vec!["Ring Rd N".into()]).messages(vec!["ACCIDENT AHEAD".into(), "SLOW DOWN".into()]).on_publish(move |e: &VmsBoardEvent| { let VmsBoardEvent::Publish(s, m) = e; said.set(format!("publish {s} {m}").into()) }))))
}

#[test]
fn vms_board_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^SLOW DOWN$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PUBLISH TO SIGN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:publish 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:publish 0 1", app.screen().texts());
}
