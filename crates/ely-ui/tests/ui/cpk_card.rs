//! 2243 CpkCard: generated from compose; renders and answers its checks.

use ely_nsh_industry::{cpk_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cpk_card().name("Bore Ø").cpk(1.12).ppk(1.04).figures(vec!["25.05".into(), "24.95".into(), "25.01".into(), "0.012".into()]))))
}

#[test]
fn cpk_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Cpk 1\\.12/").unwrap(), "missing {}; on screen: {:?}", "label:/Cpk 1\\.12/", app.screen().texts());
    assert!(app.screen().matches("text:NOT CAPABLE").unwrap(), "missing {}; on screen: {:?}", "text:NOT CAPABLE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_BASIS".into(), "QV0S0".into()), ("CK_CAPABLE".into(), "QV1S0".into()), ("CK_CPK".into(), "QV2S0".into()), ("CK_NOT".into(), "QV3S0".into()), ("CK_PPK".into(), "QV4S0".into()), ("CK_TERMS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cpk_card().name("Bore Ø").cpk(1.12).ppk(1.04).figures(vec!["25.05".into(), "24.95".into(), "25.01".into(), "0.012".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cpk_card().name("Bore Ø").cpk(1.12).ppk(1.04).figures(vec!["25.05".into(), "24.95".into(), "25.01".into(), "0.012".into()]))))
}

#[test]
fn cpk_card_overrides_copy() {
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
