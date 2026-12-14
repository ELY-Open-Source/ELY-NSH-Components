//! 1457 FormatResolution: generated from compose; renders and answers its checks.

use ely_nsh_video::{format_resolution};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FR_CHECKED".into(), "QV0S0 {item}".into()), ("FR_CODEC".into(), "QV1S0".into()), ("FR_PICK".into(), "QV2S0".into()), ("FR_RATE".into(), "QV3S0".into()), ("FR_RATES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("FR_RESOLUTION".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(format_resolution().resolutions(vec!["4K".into()]).codecs(vec!["ProRes 422".into(), "H.265".into()]).uses(vec!["Edit".into(), "Small".into()]).on_rate(move |i: &u32| said.set(format!("rate {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(format_resolution().resolutions(vec!["4K".into()]).codecs(vec!["ProRes 422".into(), "H.265".into()]).uses(vec!["Edit".into(), "Small".into()]).on_rate(move |i: &u32| said.set(format!("rate {i}").into())))))
}

#[test]
fn format_resolution_overrides_copy() {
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
