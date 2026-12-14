//! 2520 SocialBenefits: generated from compose; renders and answers its checks.

use ely_nsh_gov::{social_benefits};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(social_benefits().benefits(vec!["Housing aid".into(), "Child allowance".into()]).features(vec!["Amount".into()]).values(vec![vec!["800 a month".into(), "300 a month".into()]]).pick(1))))
}

#[test]
fn social_benefits_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^800 a month$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^800 a month$/i", app.screen().texts());
    assert!(app.screen().matches("text:BEST MATCH").unwrap(), "missing {}; on screen: {:?}", "text:BEST MATCH", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_BEST".into(), "QV0S0".into()), ("SB_NOTE".into(), "QV1S0".into()), ("SB_NOTE_BODY".into(), "QV2S0".into()), ("SB_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(social_benefits().benefits(vec!["Housing aid".into(), "Child allowance".into()]).features(vec!["Amount".into()]).values(vec![vec!["800 a month".into(), "300 a month".into()]]).pick(1))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(social_benefits().benefits(vec!["Housing aid".into(), "Child allowance".into()]).features(vec!["Amount".into()]).values(vec![vec!["800 a month".into(), "300 a month".into()]]).pick(1))))
}

#[test]
fn social_benefits_overrides_copy() {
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
