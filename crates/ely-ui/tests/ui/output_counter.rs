//! 2226 OutputCounter: generated from compose; renders and answers its checks.

use ely_nsh_industry::{output_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_counter().count(612).target(800).rate(76.0))))
}

#[test]
fn output_counter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Units produced/").unwrap(), "missing {}; on screen: {:?}", "label:/Units produced/", app.screen().texts());
    assert!(app.screen().matches("text:/800/").unwrap(), "missing {}; on screen: {:?}", "text:/800/", app.screen().texts());
    assert!(app.screen().matches("text:/76/").unwrap(), "missing {}; on screen: {:?}", "text:/76/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OC_MADE".into(), "QV0S0".into()), ("OC_OF".into(), "QV1S0 {n}".into()), ("OC_PERCENT".into(), "QV2S0 {value}".into()), ("OC_PLAN".into(), "QV3S0".into()), ("OC_RATE".into(), "QV4S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_counter().count(612).target(800).rate(76.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_counter().count(612).target(800).rate(76.0))))
}

#[test]
fn output_counter_overrides_copy() {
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
