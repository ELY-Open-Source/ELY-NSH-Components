//! 0506 QrScanPay: generated from compose; renders and answers its checks.

use ely_nsh_banking::{qr_scan_pay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(qr_scan_pay().merchant("CAFE NORD").src("stream://camera"))))
}

#[test]
fn qr_scan_pay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Point camera at a payment QR code to scan.").unwrap(), "missing {}; on screen: {:?}", "text:Point camera at a payment QR code to scan.", app.screen().texts());
    app.press("label:Capture").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:CAFE NORD").unwrap(), "missing {}; on screen: {:?}", "text:CAFE NORD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QS_AIM".into(), "QV0S0".into()), ("QS_AMOUNT".into(), "QV1S0".into()), ("QS_CAMERA".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6".into()), ("QS_FOUND".into(), "QV3S0".into()), ("QS_PAY".into(), "QV4S0".into()), ("QS_VIEWFINDER".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(qr_scan_pay().merchant("CAFE NORD").src("stream://camera"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(qr_scan_pay().merchant("CAFE NORD").src("stream://camera"))))
}

#[test]
fn qr_scan_pay_overrides_copy() {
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
