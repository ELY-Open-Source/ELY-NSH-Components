//! 0625 BarcodeScanSearch: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{barcode_scan_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(barcode_scan_search().found("4006381333931").on_search(move |c: &String| said.set(format!("code {c}").into()))))
}

#[test]
fn barcode_scan_search_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Align the product barcode inside the frame or enter the EAN manually.").unwrap(), "missing {}; on screen: {:?}", "text:Align the product barcode inside the frame or enter the EAN manually.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BS_CAMERA".into(), "QV0S0".into()), ("BS_CODE".into(), "QV1S0".into()), ("BS_CONTROLS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6".into()), ("BS_HINT".into(), "QV3S0".into()), ("BS_PLACEHOLDER".into(), "QV4S0".into()), ("BS_SEARCH".into(), "QV5S0".into()), ("BS_TYPE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(barcode_scan_search().found("4006381333931").on_search(move |c: &String| said.set(format!("code {c}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(barcode_scan_search().found("4006381333931").on_search(move |c: &String| said.set(format!("code {c}").into()))))
}

#[test]
fn barcode_scan_search_overrides_copy() {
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
