//! 0470 InviteRewardCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{invite_reward_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_reward_card().code("ELY-7Q2K").link("https://ely.example/i/7Q2K").on_share(move || said.set("share".into()))))
}

#[test]
fn invite_reward_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IR_BODY".into(), "QV0S0".into()), ("IR_COPY".into(), "QV1S0".into()), ("IR_FIGURES".into(), "QV2S0".into()), ("IR_FIGURE_NAMES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("IR_QR".into(), "QV4S0".into()), ("IR_SHARE".into(), "QV5S0".into()), ("IR_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_reward_card().code("ELY-7Q2K").link("https://ely.example/i/7Q2K").on_share(move || said.set("share".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_reward_card().code("ELY-7Q2K").link("https://ely.example/i/7Q2K").on_share(move || said.set("share".into()))))
}

#[test]
fn invite_reward_card_overrides_copy() {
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
