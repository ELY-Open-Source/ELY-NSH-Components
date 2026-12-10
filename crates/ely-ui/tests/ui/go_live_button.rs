//! 1482 GoLiveButton: generated from compose; renders and answers its checks.

use ely_video::{go_live_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(go_live_button().live(true))))
}

#[test]
fn go_live_button_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO END STREAM").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO END STREAM", app.screen().texts());
    assert!(app.screen().matches("text:ON AIR").unwrap(), "missing {}; on screen: {:?}", "text:ON AIR", app.screen().texts());
}
