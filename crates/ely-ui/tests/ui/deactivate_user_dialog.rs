//! 1099 DeactivateUserDialog: generated from compose; renders and answers its checks.

use ely_saas::{deactivate_user_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(deactivate_user_dialog().open(true).name("Ben Lund").people(vec!["Ana Berg".into()]).on_cancel(move || said.set("cancel".into()))))
}

#[test]
fn deactivate_user_dialog_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Deactivating revokes sign-in access and API keys. Reassign owned assets first.").unwrap(), "missing {}; on screen: {:?}", "text:Deactivating revokes sign-in access and API keys. Reassign owned assets first.", app.screen().texts());
    assert!(app.screen().matches("text:HOLD TO DEACTIVATE").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO DEACTIVATE", app.screen().texts());
}
