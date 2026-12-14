//! 0664 DeliveryRatingPrompt: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{delivery_rating_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_rating_prompt().courier("JONAS")))
}

#[test]
fn delivery_rating_prompt_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ON TIME").unwrap(), "missing {}; on screen: {:?}", "text:ON TIME", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DR_SEND".into(), "QV0S0".into()), ("DR_STAR".into(), "QV1S0 {n} {total}".into()), ("DR_STARS".into(), "QV2S0".into()), ("DR_STARS_OF".into(), "QV3S0 {n} {total}".into()), ("DR_TAGS".into(), "QV4S0".into()), ("DR_TAG_NAMES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("DR_THANKS".into(), "QV6S0".into()), ("DR_THANKS_BODY".into(), "QV7S0".into()), ("DR_TITLE".into(), "QV8S0 {courier}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_rating_prompt().courier("JONAS")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_rating_prompt().courier("JONAS")))
}

#[test]
fn delivery_rating_prompt_overrides_copy() {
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
