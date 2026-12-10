//! 2281 CompressedAir: generated from compose; renders and answers its checks.

use ely_industry::{compressed_air};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressed_air().pressure(6.8).compressors(vec!["C-1".into(), "C-2".into()]).loads(vec![82.0, 0.0]).leak("14% of output"))))
}

#[test]
fn compressed_air_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14% of output").unwrap(), "missing {}; on screen: {:?}", "text:14% of output", app.screen().texts());
    assert!(app.screen().matches("label:/C-1/").unwrap(), "missing {}; on screen: {:?}", "label:/C-1/", app.screen().texts());
}
