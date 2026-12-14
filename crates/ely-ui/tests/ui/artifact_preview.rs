//! 2540 ArtifactPreview: generated from compose; renders and answers its checks.

use ely_nsh_ai::{artifact_preview};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AP_COPY".into(), "QV0S0".into()), ("AP_DOWNLOAD".into(), "QV1S0".into()), ("AP_MISSING".into(), "QV2S0".into()), ("AP_VIEW".into(), "QV3S0".into()), ("AP_VIEWS".into(), "QV4S0 | QV4S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(artifact_preview().title("Fare chart").version("v3").code("<svg/>").file("chart.svg").on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(artifact_preview().title("Fare chart").version("v3").code("<svg/>").file("chart.svg").on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn artifact_preview_overrides_copy() {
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
