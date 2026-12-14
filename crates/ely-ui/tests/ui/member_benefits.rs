//! 2034 MemberBenefits: generated from compose; renders and answers its checks.

use ely_nsh_media::{member_benefits};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_benefits().benefits(vec!["Chat".into(), "Calls".into()]).tiers(vec![0, 2]).on_upgrade(move |t: &u32| said.set(format!("tier {t}").into())))))
}

#[test]
fn member_benefits_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Patron/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tier 2").unwrap(), "missing {}; on screen: {:?}", "text:said:tier 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MB_TIERS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("MB_TITLE".into(), "QV1S0".into()), ("MB_UNLOCK".into(), "QV2S0 {tier}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_benefits().benefits(vec!["Chat".into(), "Calls".into()]).tiers(vec![0, 2]).on_upgrade(move |t: &u32| said.set(format!("tier {t}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_benefits().benefits(vec!["Chat".into(), "Calls".into()]).tiers(vec![0, 2]).on_upgrade(move |t: &u32| said.set(format!("tier {t}").into())))))
}

#[test]
fn member_benefits_overrides_copy() {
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
