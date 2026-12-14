//! 2249 GaugeRnR: generated from compose; renders and answers its checks.

use ely_nsh_industry::{gauge_rn_r};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gauge_rn_r().gauge("CMM-2").grr(18.4).sources(vec![12.0, 6.4, 81.6]).categories(7))))
}

#[test]
fn gauge_rn_r_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MARGINAL").unwrap(), "missing {}; on screen: {:?}", "text:MARGINAL", app.screen().texts());
    assert!(app.screen().matches("label:/Distinct categories 7/").unwrap(), "missing {}; on screen: {:?}", "label:/Distinct categories 7/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GR_BAD".into(), "QV0S0".into()), ("GR_GOOD".into(), "QV1S0".into()), ("GR_GRR".into(), "QV2S0".into()), ("GR_MAYBE".into(), "QV3S0".into()), ("GR_NDC".into(), "QV4S0".into()), ("GR_PERCENT".into(), "QV5S0".into()), ("GR_SOURCES".into(), "QV6S0".into()), ("GR_SOURCE_NAMES".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("GR_TOTAL".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gauge_rn_r().gauge("CMM-2").grr(18.4).sources(vec![12.0, 6.4, 81.6]).categories(7))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gauge_rn_r().gauge("CMM-2").grr(18.4).sources(vec![12.0, 6.4, 81.6]).categories(7))))
}

#[test]
fn gauge_rn_r_overrides_copy() {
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
