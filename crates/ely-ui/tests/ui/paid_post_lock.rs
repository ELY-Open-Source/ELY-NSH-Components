//! 2037 PaidPostLock: generated from compose; renders and answers its checks.

use ely_nsh_media::{paid_post_lock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(paid_post_lock().title("Notes").price("$3").on_unlock(move || said.set("unlock".into())))))
}

#[test]
fn paid_post_lock_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNLOCK POST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:unlock").unwrap(), "missing {}; on screen: {:?}", "text:said:unlock", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PL_HIDDEN".into(), "QV0S0".into()), ("PL_LOCKED".into(), "QV1S0".into()), ("PL_PRICE".into(), "QV2S0 {price}".into()), ("PL_UNLOCK".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(paid_post_lock().title("Notes").price("$3").on_unlock(move || said.set("unlock".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(paid_post_lock().title("Notes").price("$3").on_unlock(move || said.set("unlock".into())))))
}

#[test]
fn paid_post_lock_overrides_copy() {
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
