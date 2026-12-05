//! ELY NSH Components: an industrial, minimal component library for Native Shell.

pub mod style;

use nsh_core::prelude::*;

#[native_module("ely-nsh")]
fn native(_registry: &mut Registry) {}
