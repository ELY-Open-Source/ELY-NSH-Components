//! 1893 ProfileQrCard: generated from compose; renders and answers its checks.

use ely_social::{profile_qr_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_qr_card().name("Mara").url("ely.to/mara").on_share(move || said.set("share".into())))))
}

#[test]
fn profile_qr_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
