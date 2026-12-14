//! 1125 IntegrationsGallery: generated from compose; renders and answers its checks.

use ely_nsh_saas::{integrations_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(integrations_gallery().names(vec!["Slack".into(), "Stripe".into()]).categories(vec!["Chat".into(), "Payments".into()]).members(vec![0, 1]).connected(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn integrations_gallery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^payments/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^stripe$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IG_ALL".into(), "QV0S0".into()), ("IG_CLEAR".into(), "QV1S0".into()), ("IG_FIND".into(), "QV2S0".into()), ("IG_FIND_HINT".into(), "QV3S0".into()), ("IG_LABEL".into(), "QV4S0".into()), ("IG_OFF".into(), "QV5S0".into()), ("IG_ON".into(), "QV6S0".into()), ("IG_TABS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(integrations_gallery().names(vec!["Slack".into(), "Stripe".into()]).categories(vec!["Chat".into(), "Payments".into()]).members(vec![0, 1]).connected(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(integrations_gallery().names(vec!["Slack".into(), "Stripe".into()]).categories(vec!["Chat".into(), "Payments".into()]).members(vec![0, 1]).connected(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn integrations_gallery_overrides_copy() {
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
