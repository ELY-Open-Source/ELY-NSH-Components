//! 1260 ReplacePreview: generated from compose; renders and answers its checks.

use ely_devtools::{replace_preview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(replace_preview().lines(vec!["let colour = 1;".into(), "x".into()]).find("colour").replace("color").on_apply(move |e: &ely_devtools::ReplacePreviewEvent| { let ely_devtools::ReplacePreviewEvent::Apply(f, r) = e; said.set(format!("apply {f} {r}").into()) }))))
}

#[test]
fn replace_preview_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/let color = 1;/").unwrap(), "missing {}; on screen: {:?}", "text:/let color = 1;/", app.screen().texts());
}
