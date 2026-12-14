//! 2216 LockoutTagout: generated from compose; renders and answers its checks.

use ely_nsh_industry::{lockout_tagout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lockout_tagout().name("Mixer 2").points(vec!["Main breaker".into()]).owners(vec!["Ana Ruiz".into()]).locked(true).on_release(move || said.set("release".into())))))
}

#[test]
fn lockout_tagout_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ISOLATED").unwrap(), "missing {}; on screen: {:?}", "text:ISOLATED", app.screen().texts());
    app.press("text:REMOVE LOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:release").unwrap(), "missing {}; on screen: {:?}", "text:said:release", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LT_APPLY".into(), "QV0S0".into()), ("LT_LIVE".into(), "QV1S0".into()), ("LT_LOCKED".into(), "QV2S0".into()), ("LT_MORE".into(), "QV3S0 {n}".into()), ("LT_MORE_LABEL".into(), "QV4S0 {n}".into()), ("LT_OWNERS".into(), "QV5S0".into()), ("LT_POINTS".into(), "QV6S0".into()), ("LT_RELEASE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lockout_tagout().name("Mixer 2").points(vec!["Main breaker".into()]).owners(vec!["Ana Ruiz".into()]).locked(true).on_release(move || said.set("release".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lockout_tagout().name("Mixer 2").points(vec!["Main breaker".into()]).owners(vec!["Ana Ruiz".into()]).locked(true).on_release(move || said.set("release".into())))))
}

#[test]
fn lockout_tagout_overrides_copy() {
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
