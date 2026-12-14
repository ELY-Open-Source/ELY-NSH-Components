import unittest

import similarity
import source

BASE = [(1, "Button"), (99, "HStack"), (100, "VStack"), (150, "Icon"), (160, "Card"), (170, "Badge")]
ROW = "h_stack().child(icon()).child(badge()).child(button())"

# The calibration samples of docs/similarity.md: two render trees and their similarity.
CALIBRATION = [
    ("same tree, other labels", 'h_stack().child(button().label("a")).child(button().label("b"))',
     'h_stack().child(button().label("x")).child(button().label("y"))', 1.00),
    ("one more button", "h_stack().child(button()).child(button())",
     "h_stack().child(button()).child(button()).child(button())", 0.71),
    ("two against four buttons", "h_stack().child(button()).child(button())",
     "h_stack().child(button()).child(button()).child(button()).child(button())", 0.56),
    ("one variant differs", "h_stack().child(button().variant(ButtonVariant::Accent)).child(button().variant(ButtonVariant::Primary))",
     "h_stack().child(button().variant(ButtonVariant::Accent)).child(button().variant(ButtonVariant::Accent))", 0.43),
    ("row against column", "h_stack().child(button()).child(button())", "v_stack().child(button()).child(button())", 0.25),
    ("an icon added", "h_stack().child(button())", "h_stack().child(icon()).child(button())", 0.60),
    ("a footer added", "card().child(v_stack().child(icon()).child(button()))",
     "card().child(v_stack().child(icon()).child(button())).child(h_stack().child(button()))", 0.64),
    ("large, one leaf less", f"card().child(v_stack(){f'.child({ROW})' * 4})",
     f"card().child(v_stack(){f'.child({ROW})' * 3}.child(h_stack().child(icon()).child(button())))", 0.94),
    ("large, one row more", f"card().child(v_stack(){f'.child({ROW})' * 4})",
     f"card().child(v_stack(){f'.child({ROW})' * 5})", 0.81),
]
NL = "\n"


def component(number, name, body, crate="ely-finance", items=""):
    text = NL.join([f"//! {number:04} {name}: a sample.", items, "#[component]",
                    f"pub fn {name}(props: {name}Props) -> impl IntoElement {{", body, "}", ""])
    return source.parse(source.CRATES / crate / "src" / f"{source.snake(name)}.rs", text)


def base():
    return [component(n, name, f"nsh_base::{source.snake(name)}()", "ely-base") for n, name in BASE]


def outline(nodes):
    return [(n.label, outline(n.children)) for n in nodes]


def read(body, items=""):
    """The outline of a sample component's render tree, and what could not be read."""
    trees, errors = similarity.scan(base() + [component(400, "Sample", body, items=items)])
    return outline(trees[400]), [e.split(": ", 1)[1] for e in errors]


def render(body):
    tree, errors = read(body)
    assert errors == [], errors
    return tree


class SimilarityTest(unittest.TestCase):
    def test_children_nest_under_their_parent(self):
        self.assertEqual(render('h_stack().gap(x).child(button().label("a")).child(icon())'),
                         [("HStack", [("Button", []), ("Icon", [])])])

    def test_bindings_are_grafted_where_used(self):
        body = "let items = dynamic(move || { let id = 1; button().variant(ButtonVariant::Quiet) }); h_stack().child(items)"
        self.assertEqual(render(body), [("HStack", [("Button[quiet]", [])])])

    def test_bindings_in_blocks(self):
        body = "let items = dynamic(move || { let b = button(); h_stack().child(b) }); view().child(items)"
        self.assertEqual(render(body), [("view", [("HStack", [("Button", [])])])])
        body = "view().child(dynamic(move || { let b = button(); h_stack().child(b) }))"
        self.assertEqual(render(body), [("view", [("HStack", [("Button", [])])])])
        body = "let row = h_stack().child(if wide { let i = icon(); card().child(i) } else { badge() }); view().child(row)"
        self.assertEqual(render(body), [("view", [("HStack", [("Card", [("Icon", [])]), ("Badge", [])])])])
        body = "h_stack().child(match size { Size::Small => icon(), _ => button() })"
        self.assertEqual(render(body), [("HStack", [("Icon", []), ("Button", [])])])

    def test_iterator_closures_yield_their_elements(self):
        body = ("let items = dynamic(move || props.items.get().into_iter().map(|i| button().label(i))"
                ".collect::<Vec<_>>()); h_stack().child(items)")
        self.assertEqual(render(body), [("HStack", [("Button", [])])])

    def test_wrapped_binding_is_the_tree(self):
        body = 'let b = nsh_base::button().child(view().child(text("x"))); state_transition(b)'
        self.assertEqual(render(body), [("nsh_base::button", [("view", [("text", [])])])])

    def test_called_closures_are_grafted_where_called(self):
        body = "let mark = move || icon(); let row = move |wide: bool| h_stack().child(mark()); view().child(row(true)).child(row(false))"
        self.assertEqual(render(body), [("view", [("HStack", [("Icon", [])]), ("HStack", [("Icon", [])])])])

    def test_canvases_have_their_drawing_calls_as_leaves(self):
        body = "canvas(move || Painter::new().line_width(1.0).begin_path().arc(0.0, 0.0, 1.0, 0.0, 1.0).stroke().fill_svg(d))"
        self.assertEqual(render(body), [("canvas", [("paint.arc", []), ("paint.stroke", []), ("paint.fill_svg", [])])])

    def test_token_colors_are_not_elements(self):
        self.assertEqual(render("view().border_color(move || color::input()).bg(tokens::color::input)"), [("view", [])])

    def test_strings_and_comments_are_not_calls(self):
        self.assertEqual(render('h_stack().child(text("button()")) // icon()'), [("HStack", [("text", [])])])
        for literal in ('"}"', '"https://x"', "'}'"):
            self.assertEqual(render(f"h_stack().child(text({literal})).child(button())"),
                             [("HStack", [("text", []), ("Button", [])])], literal)

    def test_qualified_calls_are_nodes(self):
        self.assertEqual(render("ely_nsh_base::h_stack().child(ely_nsh_base::button()).child(nsh_core::prelude::view())"),
                         [("HStack", [("Button", []), ("view", [])])])

    def test_returns_crate_paths_branches_and_non_constructors(self):
        self.assertEqual(render("return view().child(button());"), [("view", [("Button", [])])])
        self.assertEqual(render("crate::h_stack().child(self::button())"), [("HStack", [("Button", [])])])
        self.assertEqual(render("let b = button(); view().child(if flag { b } else { b })"),
                         [("view", [("Button", []), ("Button", [])])])
        self.assertEqual(render("let t = nsh_base::theme(); nsh_base::plot::line()"), [("nsh_base::line", [])])
        self.assertEqual(render("view().child(dynamic(move || { if x { return button(); } icon() }))"),
                         [("view", [("Icon", []), ("Button", [])])])

    def test_unreadable_forms_are_errors(self):
        cases = [
            ("view().child(row())", "fn row() -> impl IntoElement { button() }", "helper fn"),
            ("view().child(self::row())", "fn row() -> impl IntoElement { button() }", "helper fn"),
            ("view().child(other::button())", "", "cannot resolve"),
            ("view().child(vec![button()])", "", "inside a macro"),
            ("view().child(go())", "use ely_nsh_base::button as go;", "renamed by `use`"),
            ("let b = button(); let b = icon(); view().child(b)", "", "shadows"),
            ("button(); view()", "", "built and dropped"),
            ("let b = button(); view()", "", "never used"),
            ("let (a, b) = (button(), icon()); view()", "", "bound by a pattern"),
        ]
        for body, items, message in cases:
            _, errors = read(body, items)
            self.assertTrue(any(message in e for e in errors), (body, errors))

    def test_calibration(self):
        found, pairs = base(), []
        for i, (name, a, b, expected) in enumerate(CALIBRATION):
            found += [component(500 + 2 * i, f"A{i}", a), component(501 + 2 * i, f"B{i}", b)]
            pairs.append((name, 500 + 2 * i, 501 + 2 * i, expected))
        trees, errors = similarity.scan(found)
        self.assertEqual(errors, [])
        profiles = similarity.profiles(trees)
        for name, a, b, expected in pairs:
            self.assertAlmostEqual(similarity.similarity(profiles[a], profiles[b]), expected, 2, name)

    def test_similar_pairs_and_batches(self):
        twin = "h_stack().child(button()).child(icon())"
        found = base() + [component(400, "A", twin), component(401, "B", twin), component(402, "C", "card()")]
        profiles = {n: p for n, p in similarity.profiles(similarity.scan(found)[0]).items() if n >= 400}
        self.assertEqual([(a, b) for a, b, _ in similarity.similar(profiles)], [(400, 401)])
        self.assertEqual(similarity.similar(profiles, {402}), [])
        self.assertEqual(len(similarity.similar(profiles, {401})), 1)

    def test_empty_trees_are_not_similar(self):
        self.assertEqual(similarity.similarity(similarity.shingles([]), similarity.shingles([])), 0.0)

    def test_batch_of(self):
        self.assertEqual(similarity.batch_of("0001-0003"), {1, 2, 3})
        self.assertEqual(similarity.batch_of("0395"), {395})
        self.assertEqual(similarity.batch_of("0141,0386-0387"), {141, 386, 387})


if __name__ == "__main__":
    unittest.main()
