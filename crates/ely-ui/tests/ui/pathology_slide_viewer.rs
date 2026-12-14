//! 0886 PathologySlideViewer: generated from compose; renders and answers its checks.

use ely_nsh_medical::{pathology_slide_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pathology_slide_viewer().case("S26-0412 A1").before("asset:/gallery/assets/take1.png").after("asset:/gallery/assets/take2.png").on_zoom(move |i: &u32| { said.set(format!("zoom {i}").into()) })))
}

#[test]
fn pathology_slide_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:40×").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 3").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PV_STAINS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("PV_ZOOM".into(), "QV1S0".into()), ("PV_ZOOMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pathology_slide_viewer().case("S26-0412 A1").before("asset:/gallery/assets/take1.png").after("asset:/gallery/assets/take2.png").on_zoom(move |i: &u32| { said.set(format!("zoom {i}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pathology_slide_viewer().case("S26-0412 A1").before("asset:/gallery/assets/take1.png").after("asset:/gallery/assets/take2.png").on_zoom(move |i: &u32| { said.set(format!("zoom {i}").into()) })))
}

#[test]
fn pathology_slide_viewer_overrides_copy() {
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
