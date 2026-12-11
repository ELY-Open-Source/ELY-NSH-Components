//! 2540 ArtifactPreview: generated from compose; renders and answers its checks.

use ely_ai::{artifact_preview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(artifact_preview().title("Fare chart").version("v3").code("<svg/>").file("chart.svg").on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn artifact_preview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SOURCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
    assert!(app.screen().matches("text:/chart\\.svg/i").unwrap(), "missing {}; on screen: {:?}", "text:/chart\\.svg/i", app.screen().texts());
}
