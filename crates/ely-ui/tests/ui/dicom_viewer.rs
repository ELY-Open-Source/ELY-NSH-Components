//! 0880 DicomViewer: generated from compose; renders and answers its checks.

use ely_nsh_medical::{dicom_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dicom_viewer().series("CT CHEST").slices(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into()))))
}

#[test]
fn dicom_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MEASURE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tool 3").unwrap(), "missing {}; on screen: {:?}", "text:said:tool 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DV_ACTIONS".into(), "QV0S0".into()), ("DV_FORMAT".into(), "QV1S0 {value}".into()), ("DV_KEYS".into(), "QV2S0 | QV2S1".into()), ("DV_NO_IMAGE".into(), "QV3S0".into()), ("DV_SLICE".into(), "QV4S0 {n} {total}".into()), ("DV_SLICES".into(), "QV5S0".into()), ("DV_TOOL".into(), "QV6S0".into()), ("DV_TOOLS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dicom_viewer().series("CT CHEST").slices(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dicom_viewer().series("CT CHEST").slices(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into()))))
}

#[test]
fn dicom_viewer_overrides_copy() {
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
