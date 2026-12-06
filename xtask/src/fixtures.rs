//! Gallery test fixtures mount at once: `open` does not wait for work outside the engine, so an await before `mount` lets a test's first step run before the fixture is on screen.

use oxc_ast::ast::{
    AwaitExpression, Expression, ForOfStatement, Function, Statement, VariableDeclaration,
    VariableDeclarationKind,
};
use oxc_ast_visit::{Visit, walk};
use oxc_syntax::scope::ScopeFlags;
use std::path::Path;

const MESSAGE: &str = "a top-level await before mount; read launch values from host.params";

/// The lines of top-level awaits (`await`, `for await`, `await using`) up to and in the fixture's `mount(...)` statement, other than a module load: `import(...)` or a catalog entry's `demo()`.
pub fn awaits_before_mount(path: &Path, text: &str) -> Result<Vec<String>, String> {
    let source_type = oxc_span::SourceType::from_path(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .with_module(true);
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, text, source_type).parse();
    if let Some(error) = parsed.diagnostics.errors().next() {
        return Err(format!("parse {}: {error}", path.display()));
    }
    let mut awaits = TopLevelAwaits::default();
    for statement in &parsed.program.body {
        awaits.visit_statement(statement);
        if mounts(statement) {
            break;
        }
    }
    let line_of = |offset: u32| text[..offset as usize].matches('\n').count() + 1;
    Ok(awaits
        .0
        .into_iter()
        .map(|at| format!("{}: {MESSAGE}", line_of(at)))
        .collect())
}

/// `mount(...);` at the top level.
fn mounts(statement: &Statement) -> bool {
    let Statement::ExpressionStatement(s) = statement else {
        return false;
    };
    let Expression::CallExpression(call) = &s.expression else {
        return false;
    };
    matches!(&call.callee, Expression::Identifier(id) if id.name == "mount")
}

/// Where awaits outside any function start, except module loads.
#[derive(Default)]
struct TopLevelAwaits(Vec<u32>);

impl<'a> Visit<'a> for TopLevelAwaits {
    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &oxc_ast::ast::ArrowFunctionExpression<'a>) {}

    fn visit_await_expression(&mut self, it: &AwaitExpression<'a>) {
        if !module_load(it.argument.without_parentheses()) {
            self.0.push(it.span.start);
        }
        self.visit_expression(&it.argument);
    }

    fn visit_for_of_statement(&mut self, it: &ForOfStatement<'a>) {
        if it.r#await {
            self.0.push(it.span.start);
        }
        walk::walk_for_of_statement(self, it);
    }

    fn visit_variable_declaration(&mut self, it: &VariableDeclaration<'a>) {
        if it.kind == VariableDeclarationKind::AwaitUsing {
            self.0.push(it.span.start);
        }
        walk::walk_variable_declaration(self, it);
    }
}

/// `import(...)`, or a call of a member named `demo` (the catalog's lazy import).
fn module_load(expression: &Expression) -> bool {
    match expression {
        Expression::ImportExpression(_) => true,
        Expression::CallExpression(call) => call
            .callee
            .as_member_expression()
            .and_then(|m| m.static_property_name())
            .is_some_and(|name| name == "demo"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(text: &str) -> Vec<String> {
        awaits_before_mount(Path::new("probe.tsx"), text).unwrap()
    }

    #[test]
    fn awaits_inside_functions_and_after_mount_are_not_top_level() {
        let text = "async function f() { await Storage.getItem(\"a\"); }\nconst g = async () => await f();\nmount(F);\nawait later();\n";
        assert!(problems(text).is_empty());
    }

    #[test]
    fn review2_1_awaits_in_the_mount_call_and_for_await_fail() {
        let one = [format!("1: {MESSAGE}")];
        assert_eq!(
            problems("mount(screenFor(await Storage.getItem(\"only\")));\n"),
            one
        );
        assert_eq!(
            problems("for await (const a of feed()) {}\nmount(F);\n"),
            one
        );
        assert_eq!(problems("await using a = open();\nmount(F);\n"), one);
        assert_eq!(
            problems("const a = [1, { b: (await x) }];\nif (await y) {}\nmount(F);\n"),
            [format!("1: {MESSAGE}"), format!("2: {MESSAGE}")]
        );
        assert_eq!(
            problems("const a = await entry.demo(await Storage.getItem(\"a\"));\nmount(F);\n"),
            one
        );
        let later = "const run = async () => { for await (const a of f()) {} };\nmount(F);\nfor await (const a of f()) {}\n";
        assert!(problems(later).is_empty());
        assert!(problems("mount(screenFor(host.params.only));\n").is_empty());
    }

    #[test]
    fn module_loads_may_be_awaited_and_other_calls_may_not() {
        assert!(problems("const D = (await entry.demo()).default;\nmount(F);\n").is_empty());
        assert!(problems("const m = await import(\"./x\");\nmount(F);\n").is_empty());
        assert_eq!(
            problems("const d = await demo();\nmount(F);\n"),
            [format!("1: {MESSAGE}")]
        );
    }
}
