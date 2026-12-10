//! 1914 AnnouncementPin: generated from compose; renders and answers its checks.

use ely_social::{announcement_pin};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(announcement_pin().message("Ride moved to 7pm").author("Ines").on_open(move || said.set("open".into())))))
}

#[test]
fn announcement_pin_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Mark read/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
