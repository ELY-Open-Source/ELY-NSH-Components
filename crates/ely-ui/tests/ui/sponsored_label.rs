//! 2042 SponsoredLabel: generated from compose; renders and answers its checks.

use ely_media::{sponsored_label};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sponsored_label().brand("Gale").on_pin(move |v: &bool| said.set(format!("pin {v}").into())))))
}

#[test]
fn sponsored_label_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAID").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pin true").unwrap(), "missing {}; on screen: {:?}", "text:said:pin true", app.screen().texts());
}
