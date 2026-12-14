//! 2140 PostMatchSummary: generated from compose; renders and answers its checks.

use ely_nsh_game::{post_match_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_match_summary().won(true).score("13–9").on_again(move || said.set("again".into())))))
}

#[test]
fn post_match_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Victory/i").unwrap(), "missing {}; on screen: {:?}", "text:/Victory/i", app.screen().texts());
    app.press("text:PLAY AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:again").unwrap(), "missing {}; on screen: {:?}", "text:said:again", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_AGAIN".into(), "QV0S0".into()), ("PS_DAMAGE".into(), "QV1S0".into()), ("PS_LEAVE".into(), "QV2S0".into()), ("PS_LOST".into(), "QV3S0".into()), ("PS_NUMBERS".into(), "QV4S0".into()), ("PS_PERCENT".into(), "QV5S0 {value}".into()), ("PS_TERMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("PS_WON".into(), "QV7S0".into()), ("PS_XP".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_match_summary().won(true).score("13–9").on_again(move || said.set("again".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_match_summary().won(true).score("13–9").on_again(move || said.set("again".into())))))
}

#[test]
fn post_match_summary_overrides_copy() {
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
