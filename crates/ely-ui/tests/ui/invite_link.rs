//! 1913 InviteLink: generated from compose; renders and answers its checks.

use ely_nsh_social::{invite_link};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(invite_link().link("ely.to/j/4KQ2").uses(3).on_expiry(move |i: &u32| said.set(format!("expiry {i}").into())))))
}

#[test]
fn invite_link_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:expiry 2").unwrap(), "missing {}; on screen: {:?}", "text:said:expiry 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IL_CANCEL".into(), "QV0S0".into()), ("IL_COPY".into(), "QV1S0".into()), ("IL_EXPIRES".into(), "QV2S0".into()), ("IL_LIMIT".into(), "QV3S0".into()), ("IL_LIMIT_HINT".into(), "QV4S0".into()), ("IL_RESET".into(), "QV5S0".into()), ("IL_RESET_ASK".into(), "QV6S0".into()), ("IL_RESET_DONE".into(), "QV7S0".into()), ("IL_RESET_YES".into(), "QV8S0".into()), ("IL_SPANS".into(), "QV9S0 | QV9S1 | QV9S2".into()), ("IL_TAG".into(), "QV10S0".into()), ("IL_UNITS".into(), "QV11S0".into()), ("IL_USED".into(), "QV12S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(invite_link().link("ely.to/j/4KQ2").uses(3).on_expiry(move |i: &u32| said.set(format!("expiry {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(invite_link().link("ely.to/j/4KQ2").uses(3).on_expiry(move |i: &u32| said.set(format!("expiry {i}").into())))))
}

#[test]
fn invite_link_overrides_copy() {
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
