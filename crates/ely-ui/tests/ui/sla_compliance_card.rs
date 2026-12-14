//! 0806 SlaComplianceCard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{sla_compliance_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sla_compliance_card().customer("NORDHUS").compliance(97.2).slas(vec!["DOCK TO STOCK".into()]).results(vec!["24 H / 19 H".into()])))
}

#[test]
fn sla_compliance_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:24 H / 19 H").unwrap(), "missing {}; on screen: {:?}", "text:24 H / 19 H", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_BREACH".into(), "QV0S0".into()), ("SA_BREACHED".into(), "QV1S0".into()), ("SA_COMPLIANCE".into(), "QV2S0".into()), ("SA_FORMAT".into(), "QV3S0 {value}".into()), ("SA_LEVELS".into(), "QV4S0".into()), ("SA_MET".into(), "QV5S0".into()), ("SA_PERCENT".into(), "QV6S0".into()), ("SA_TITLE".into(), "QV7S0".into()), ("SA_TREND".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sla_compliance_card().customer("NORDHUS").compliance(97.2).slas(vec!["DOCK TO STOCK".into()]).results(vec!["24 H / 19 H".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sla_compliance_card().customer("NORDHUS").compliance(97.2).slas(vec!["DOCK TO STOCK".into()]).results(vec!["24 H / 19 H".into()])))
}

#[test]
fn sla_compliance_card_overrides_copy() {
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
