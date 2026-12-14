//! 0881 ImageSeriesStrip: generated from compose; renders and answers its checks.

use ely_nsh_medical::{image_series_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(image_series_strip().images(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).series(vec!["AXIAL".into(), "CORONAL".into()])))
}

#[test]
fn image_series_strip_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AXIAL").unwrap(), "missing {}; on screen: {:?}", "text:AXIAL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IS_COUNT".into(), "QV0S0".into()), ("IS_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 {index} {count}".into()), ("IS_LABEL".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(image_series_strip().images(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).series(vec!["AXIAL".into(), "CORONAL".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(image_series_strip().images(vec!["asset:/gallery/assets/take1.png".into(), "asset:/gallery/assets/take2.png".into()]).series(vec!["AXIAL".into(), "CORONAL".into()])))
}

#[test]
fn image_series_strip_overrides_copy() {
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
