//! 2120 CharacterCreator: generated from compose; renders and answers its checks.

use ely_nsh_game::{character_creator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(character_creator().name("Mira").on_random(move || said.set("random".into())))))
}

#[test]
fn character_creator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RANDOMIZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:random").unwrap(), "missing {}; on screen: {:?}", "text:said:random", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_BODIES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CC_BODY".into(), "QV1S0".into()), ("CC_BUILD".into(), "QV2S0".into()), ("CC_DONE".into(), "QV3S0".into()), ("CC_DYE".into(), "QV4S0".into()), ("CC_DYES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9".into()), ("CC_HEIGHT".into(), "QV6S0".into()), ("CC_NAME".into(), "QV7S0".into()), ("CC_NAME_HINT".into(), "QV8S0".into()), ("CC_RANDOM".into(), "QV9S0".into()), ("CC_TITLE".into(), "QV10S0".into()), ("CC_UNNAMED".into(), "QV11S0".into()), ("CC_VALUE".into(), "QV12S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(character_creator().name("Mira").on_random(move || said.set("random".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(character_creator().name("Mira").on_random(move || said.set("random".into())))))
}

#[test]
fn character_creator_overrides_copy() {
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
