//! 1947 SensitiveMediaBlur: generated from compose; renders and answers its checks.

use ely_social::{sensitive_media_blur};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sensitive_media_blur().reason("Graphic content").on_view(move || said.set("view".into())))))
}

#[test]
fn sensitive_media_blur_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW MEDIA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view").unwrap(), "missing {}; on screen: {:?}", "text:said:view", app.screen().texts());
}
