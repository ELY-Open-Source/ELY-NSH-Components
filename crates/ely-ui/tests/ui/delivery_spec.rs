//! 1474 DeliverySpec: generated from compose; renders and answers its checks.

use ely_nsh_video::{delivery_spec};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(delivery_spec().outlet("Northline TV").specs(vec!["MXF".into(), "XDCAM HD".into()]).note("Loudness over -23 LUFS is rejected."))))
}

#[test]
fn delivery_spec_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/-23 LUFS/").unwrap(), "missing {}; on screen: {:?}", "text:/-23 LUFS/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_INDEX".into(), "QV0S0".into()), ("DS_NOTE".into(), "QV1S0".into()), ("DS_TERMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into()), ("DS_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(delivery_spec().outlet("Northline TV").specs(vec!["MXF".into(), "XDCAM HD".into()]).note("Loudness over -23 LUFS is rejected."))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(delivery_spec().outlet("Northline TV").specs(vec!["MXF".into(), "XDCAM HD".into()]).note("Loudness over -23 LUFS is rejected."))))
}

#[test]
fn delivery_spec_overrides_copy() {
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
