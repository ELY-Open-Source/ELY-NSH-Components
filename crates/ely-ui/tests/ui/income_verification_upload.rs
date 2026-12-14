//! 0554 IncomeVerificationUpload: generated from compose; renders and answers its checks.

use ely_nsh_banking::{income_verification_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(income_verification_upload().files(vec!["paystub.pdf".into()]).progress(vec![1.0]).states(vec![2]))))
}

#[test]
fn income_verification_upload_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PAYSTUB.PDF").unwrap(), "missing {}; on screen: {:?}", "text:PAYSTUB.PDF", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IU_DROP".into(), "QV0S0".into()), ("IU_DROP_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 {n} | QV1S5".into()), ("IU_NEEDED".into(), "QV2S0".into()), ("IU_PAPERS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("IU_PAPER_HINTS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("IU_QUEUE".into(), "QV5S0".into()), ("IU_UPLOAD_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 {name} | QV6S6 {rate} | QV6S7 {eta} | QV6S8 {n} {total} | QV6S9 | QV6S10 | QV6S11 | QV6S12".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(income_verification_upload().files(vec!["paystub.pdf".into()]).progress(vec![1.0]).states(vec![2]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(income_verification_upload().files(vec!["paystub.pdf".into()]).progress(vec![1.0]).states(vec![2]))))
}

#[test]
fn income_verification_upload_overrides_copy() {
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
