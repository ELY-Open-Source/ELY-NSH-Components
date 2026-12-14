//! 2219 MtbfMttrCard: generated from compose; renders and answers its checks.

use ely_nsh_industry::{mtbf_mttr_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mtbf_mttr_card().mtbf(412.0).mttr(3.4).mtbf_trend(vec![380.0, 412.0]).mttr_trend(vec![4.0, 3.4]).period("30 d"))))
}

#[test]
fn mtbf_mttr_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/412/").unwrap(), "missing {}; on screen: {:?}", "text:/412/", app.screen().texts());
    assert!(app.screen().matches("text:/3\\.4/").unwrap(), "missing {}; on screen: {:?}", "text:/3\\.4/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MM_BETTER".into(), "QV0S0 {delta}".into()), ("MM_HOURS".into(), "QV1S0 {n}".into()), ("MM_MTBF".into(), "QV2S0".into()), ("MM_MTTR".into(), "QV3S0".into()), ("MM_WORSE".into(), "QV4S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mtbf_mttr_card().mtbf(412.0).mttr(3.4).mtbf_trend(vec![380.0, 412.0]).mttr_trend(vec![4.0, 3.4]).period("30 d"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mtbf_mttr_card().mtbf(412.0).mttr(3.4).mtbf_trend(vec![380.0, 412.0]).mttr_trend(vec![4.0, 3.4]).period("30 d"))))
}

#[test]
fn mtbf_mttr_card_overrides_copy() {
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
