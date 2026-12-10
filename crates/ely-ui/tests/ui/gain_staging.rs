//! 1304 GainStaging: generated from compose; renders and answers its checks.

use ely_audio::{gain_staging};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gain_staging().stages(vec!["Input".into(), "EQ".into()]).inputs(vec![-18.0, -12.0]).outputs(vec![-12.0, -2.0]).ceiling(-6.0).on_select(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[test]
fn gain_staging_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STAGE CLIPPING").unwrap(), "missing {}; on screen: {:?}", "text:STAGE CLIPPING", app.screen().texts());
    app.press("text:/^EQ$/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stage 1").unwrap(), "missing {}; on screen: {:?}", "text:said:stage 1", app.screen().texts());
}
