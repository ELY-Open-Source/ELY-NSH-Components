//! 1457 FormatResolution: generated from compose; renders and answers its checks.

use ely_video::{format_resolution};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(format_resolution().resolutions(vec!["4K".into()]).codecs(vec!["ProRes 422".into(), "H.265".into()]).uses(vec!["Edit".into(), "Small".into()]).on_rate(move |i: &u32| said.set(format!("rate {i}").into())))))
}

#[test]
fn format_resolution_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:30").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rate 2").unwrap(), "missing {}; on screen: {:?}", "text:said:rate 2", app.screen().texts());
}
