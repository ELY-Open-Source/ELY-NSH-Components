//! 0418 CompanyProfileCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{company_profile_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(company_profile_card().name("Apple").symbol("AAPL").about("Makes phones.").facts(vec!["TECHNOLOGY".into()]).site("apple.com")))
}

#[test]
fn company_profile_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TECHNOLOGY").unwrap(), "missing {}; on screen: {:?}", "text:TECHNOLOGY", app.screen().texts());
    assert!(app.screen().matches("text:APPLE.COM").unwrap(), "missing {}; on screen: {:?}", "text:APPLE.COM", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_FACTS".into(), "QV0S0".into()), ("CP_FACT_NAMES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("CP_LESS".into(), "QV2S0".into()), ("CP_MORE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(company_profile_card().name("Apple").symbol("AAPL").about("Makes phones.").facts(vec!["TECHNOLOGY".into()]).site("apple.com")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(company_profile_card().name("Apple").symbol("AAPL").about("Makes phones.").facts(vec!["TECHNOLOGY".into()]).site("apple.com")))
}

#[test]
fn company_profile_card_overrides_copy() {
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
