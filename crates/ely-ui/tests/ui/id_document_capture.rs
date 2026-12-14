//! 0571 IdDocumentCapture: generated from compose; renders and answers its checks.

use ely_nsh_banking::{id_document_capture};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(id_document_capture().src("stream://camera").on_capture(move |e: &ely_nsh_banking::IdDocumentCaptureEvent| { let ely_nsh_banking::IdDocumentCaptureEvent::Capture(k, s) = e; said.set(format!("shot {k} {s}").into()) }))))
}

#[test]
fn id_document_capture_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Capture").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shot 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:shot 0 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ID_BACK".into(), "QV0S0".into()), ("ID_CAMERA".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("ID_FRONT".into(), "QV2S0".into()), ("ID_KIND".into(), "QV3S0".into()), ("ID_KINDS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("ID_NONE".into(), "QV5S0".into()), ("ID_SIDES".into(), "QV6S0 | QV6S1".into()), ("ID_VIEWFINDER".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(id_document_capture().src("stream://camera").on_capture(move |e: &ely_nsh_banking::IdDocumentCaptureEvent| { let ely_nsh_banking::IdDocumentCaptureEvent::Capture(k, s) = e; said.set(format!("shot {k} {s}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(id_document_capture().src("stream://camera").on_capture(move |e: &ely_nsh_banking::IdDocumentCaptureEvent| { let ely_nsh_banking::IdDocumentCaptureEvent::Capture(k, s) = e; said.set(format!("shot {k} {s}").into()) }))))
}

#[test]
fn id_document_capture_overrides_copy() {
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
