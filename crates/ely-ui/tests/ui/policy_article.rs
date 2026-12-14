//! 2426 PolicyArticle: generated from compose; renders and answers its checks.

use ely_nsh_gov::{policy_article};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_article().title("Rent subsidy rules").number("No. 14").headings(vec!["Scope".into(), "Amounts".into()]).sections(vec!["Who it covers.".into(), "Up to 800 a month.".into()]))))
}

#[test]
fn policy_article_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Who it covers.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Who it covers.$/i", app.screen().texts());
    app.press("text:/^Amounts$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Up to 800 a month.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Up to 800 a month.$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PA_CONTENTS".into(), "QV0S0".into()), ("PA_FACTS".into(), "QV1S0".into()), ("PA_HERE".into(), "QV2S0 {heading}".into()), ("PA_TERMS".into(), "QV3S0 | QV3S1 | QV3S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_article().title("Rent subsidy rules").number("No. 14").headings(vec!["Scope".into(), "Amounts".into()]).sections(vec!["Who it covers.".into(), "Up to 800 a month.".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_article().title("Rent subsidy rules").number("No. 14").headings(vec!["Scope".into(), "Amounts".into()]).sections(vec!["Who it covers.".into(), "Up to 800 a month.".into()]))))
}

#[test]
fn policy_article_overrides_copy() {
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
