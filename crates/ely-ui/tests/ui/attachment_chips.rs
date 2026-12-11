//! 2534 AttachmentChips: generated from compose; renders and answers its checks.

use ely_ai::{attachment_chips};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(attachment_chips().files(vec!["brief.pdf".into()]).sizes(vec![2048.0]).limit(10240.0))))
}

#[test]
fn attachment_chips_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/brief\\.pdf/i").unwrap(), "missing {}; on screen: {:?}", "text:/brief\\.pdf/i", app.screen().texts());
    assert!(app.screen().matches("label:/Attachment budget/i").unwrap(), "missing {}; on screen: {:?}", "label:/Attachment budget/i", app.screen().texts());
}
