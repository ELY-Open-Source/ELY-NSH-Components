//! 1376 CrossfadeSetting: generated from compose; renders and answers its checks.

use ely_audio::{crossfade_setting};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crossfade_setting().seconds(6.0).on_enable(move |v: &bool| said.set(format!("on {v}").into())))))
}

#[test]
fn crossfade_setting_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Crossfade tracks").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on true").unwrap(), "missing {}; on screen: {:?}", "text:said:on true", app.screen().texts());
}
