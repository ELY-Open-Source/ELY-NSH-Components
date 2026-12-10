//! 0688 VariantMatrixEditor: generated from compose; renders and answers its checks.

use ely_commerce::{variant_matrix_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(variant_matrix_editor().colors(vec!["SAND".into()]).sizes(vec!["M".into()]).cells(vec![vec!["SH-SM".into(), "29".into(), "14".into()]])))
}

#[test]
fn variant_matrix_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SH-SM").unwrap(), "missing {}; on screen: {:?}", "text:SH-SM", app.screen().texts());
}
