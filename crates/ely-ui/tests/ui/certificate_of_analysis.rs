//! 2255 CertificateOfAnalysis: generated from compose; renders and answers its checks.

use ely_nsh_industry::{certificate_of_analysis};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_of_analysis().product("Resin R-40").lot("L-0420").rows(vec![vec!["Viscosity".into(), "ASTM D2196".into(), "800-1200".into(), "1010".into()]]).code("https://coa.example/L-0420").on_download(move || said.set("download".into())))))
}

#[test]
fn certificate_of_analysis_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1010").unwrap(), "missing {}; on screen: {:?}", "text:1010", app.screen().texts());
    app.press("text:DOWNLOAD COA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CF_DOWNLOAD".into(), "QV1S0".into()), ("CF_EMPTY".into(), "QV2S0".into()), ("CF_LOT".into(), "QV3S0 {lot}".into()), ("CF_RESULTS".into(), "QV4S0".into()), ("CF_SCAN".into(), "QV5S0".into()), ("CF_SORT".into(), "QV6S0 {column}".into()), ("CF_VERIFY".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_of_analysis().product("Resin R-40").lot("L-0420").rows(vec![vec!["Viscosity".into(), "ASTM D2196".into(), "800-1200".into(), "1010".into()]]).code("https://coa.example/L-0420").on_download(move || said.set("download".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_of_analysis().product("Resin R-40").lot("L-0420").rows(vec![vec!["Viscosity".into(), "ASTM D2196".into(), "800-1200".into(), "1010".into()]]).code("https://coa.example/L-0420").on_download(move || said.set("download".into())))))
}

#[test]
fn certificate_of_analysis_overrides_copy() {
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
