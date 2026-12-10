//! 0388 FillNotification: generated from compose; renders and answers its checks.

use ely_finance::{fill_notification};
use nsh_core::prelude::*;

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let open = signal(false); view().child(ely_base::button().label("raise").on_press(move || open.set(true))).child(fill_notification().open(open).fill(vec!["BOUGHT".into(), "100".into(), "AAPL".into(), "189.30".into()]).on_view(move || said.set("view".into()))) }))
}

#[test]
fn fill_notification_answers_its_checks() {
    let (mut app, _) = start_on::<Probe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("RAISE").unwrap();
    app.run_for(std::time::Duration::from_millis(100)).unwrap();
    assert!(app.screen().matches("text:ORDER FILLED").unwrap(), "missing {}; on screen: {:?}", "text:ORDER FILLED", app.screen().texts());
    app.press("text:VIEW FILL").unwrap();
    app.run_for(std::time::Duration::from_millis(200)).unwrap();
    assert!(app.screen().matches("text:said:view").unwrap(), "missing {}; on screen: {:?}", "text:said:view", app.screen().texts());
}
