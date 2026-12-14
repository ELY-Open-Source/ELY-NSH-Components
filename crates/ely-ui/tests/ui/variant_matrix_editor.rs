//! 0688 VariantMatrixEditor: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{variant_matrix_editor};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("VM_EDIT".into(), "QV1S0 {cell}".into()), ("VM_INVALID".into(), "QV2S0".into()), ("VM_LABEL".into(), "QV3S0".into()), ("VM_PAIR".into(), "QV4S0 {color} {size}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(variant_matrix_editor().colors(vec!["SAND".into()]).sizes(vec!["M".into()]).cells(vec![vec!["SH-SM".into(), "29".into(), "14".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(variant_matrix_editor().colors(vec!["SAND".into()]).sizes(vec!["M".into()]).cells(vec![vec!["SH-SM".into(), "29".into(), "14".into()]])))
}

#[test]
fn variant_matrix_editor_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
