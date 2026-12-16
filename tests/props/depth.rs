//! Properties of how deeply a file can nest: past the limit, the scan fails where the nesting
//! passes it, and under it, code that goes on long without nesting scans as usual.

use std::sync::Arc;

use docov::{
    Rules, Scope, check,
    collect::depth::{LIMIT, too_deep},
    scan,
};
use hegel::{TestCase, generators as gs};
use oxc_span::SourceType;

/// Statements that nest a little, with every kind of token the depth reads, valid TypeScript and
/// TSX both.
const FLAT: [&str; 32] = [
    "x = typeof\u{a0}y;\u{2028}x = \u{540d}\u{524d}\u{feff};\n",
    "// a ((\n",
    "/* [[\n */ /* ( */\n",
    "x = '((' + \"[[\" + 'a\\'b' + 'c]d';\n",
    "x = /[(/]\\(/g.test(y);\n",
    "x = `a\\`${y}b$c${`${z}`}`;\n",
    "x = .5 + 1.5 + y.if + y?.z ?? w;\n",
    "x = y == z != w === v !== u <= t >= s << 1 >> 2;\n",
    "x = y++ + ++y - y-- - --y + -y + +y + ~y + !y;\n",
    "x = y ** 2 % 3 & 4 | 5 ^ 6 && 7 || 8;\n",
    "x = [...y], { ...z };\n",
    "x = (y) => y ? z : w;\n",
    "if (y) /re/.test(z);\nelse z();\n",
    "do y(); while (z);\n",
    "for (;;) break;\nwhile (y) break;\n",
    "switch (y) { case 1: default: }\n",
    "l: for (;;) break l;\n",
    "x = y\n!z\nx = y\n~z\nx = y\n'z'\nx = y\nz = w\n",
    "x = y\ninstanceof Z\n",
    "x = y instanceof Z || 'a' in z;\n",
    "x = !y && -z + typeof w | void v, delete y.z;\n",
    "x = new Y() / 2 / await z;\n",
    "x = y < z;\nx = f(y < z);\nx = f<Y>(z);\n",
    "x = y\r\n\t;\n",
    "x = of / 2;\n",
    "@d class C { #p = 1; *g() { yield this.#p; } }\n",
    "if (y) {}if (z) {} else {}\n",
    "x = y! as Z satisfies W;\n",
    "x = {a: 1, b: y ? 1 : 2};\n",
    "type T = keyof A | readonly B[];\ntype U<T> = T extends [infer V] ? V : never;\n",
    "function h(a?: B): asserts a is B {}\n",
    "x = y, z;\n",
];

/// The same, valid in TypeScript only.
const TS: [&str; 1] = ["x = <Y>z;\n"];

/// The same, valid in TSX only.
const TSX: [&str; 6] = [
    "x = <a>:(</a>;\n",
    "x = <a /* c */ b=\"(\" c='[' d={1} {...e} />;\n",
    "x = <a.b c:d=\"1\"><>text ( [ ) ] {y}</></a.b>;\n",
    "x = <T,>(y: T) => y;\n",
    "x = <T extends U>(y: T) => y;\n",
    "x = <a>)</a>;\n",
];

/// Where nesting goes: around a value, a type, or a generator's statement.
#[derive(Clone, Copy, Debug)]
enum Place {
    Value,
    Type,
    Statement,
}

impl Place {
    /// What goes before the nesting and after it.
    fn around(self) -> (&'static str, &'static str) {
        match self {
            Self::Value => ("export const x = ", ";\n"),
            Self::Type => ("export type X = ", ";\n"),
            Self::Statement => ("export function* g() { ", " }\n"),
        }
    }
}

/// Ways to nest, each a level or more each time: where, what opens it, what's innermost, what
/// closes it, and whether only TSX has it.
const NESTING: [(Place, &str, &str, &str, bool); 31] = [
    (Place::Value, "new\u{a0}", "F", "", false),
    (Place::Value, "[", "1", "]", false),
    (Place::Value, "(", "1", ")", false),
    (Place::Value, "{a: ", "1", "}", false),
    (Place::Value, "f(", "1", ")", false),
    (Place::Value, "`${", "1", "}`", false),
    (Place::Value, "!", "a", "", false),
    (Place::Value, "~", "a", "", false),
    (Place::Value, "- ", "a", "", false),
    (Place::Value, "typeof ", "a", "", false),
    (Place::Value, "new F(", "1", ")", false),
    (Place::Value, "a ? b : ", "1", "", false),
    (Place::Value, "(a) => ", "1", "", false),
    (Place::Value, "[...", "a", "]", false),
    (Place::Value, "a = ", "1", "", false),
    (Place::Value, "<a>", "1", "</a>", true),
    (Place::Value, "<a>{", "1", "}</a>", true),
    (Place::Value, "<a b={", "1", "} />", true),
    (Place::Type, "[", "A", "]", false),
    (Place::Type, "A<", "B", ">", false),
    (Place::Type, "keyof ", "A", "", false),
    (Place::Type, "(", "A", ")", false),
    (Place::Type, "{ a: ", "A", " }", false),
    (Place::Type, "() => ", "A", "", false),
    (Place::Type, "A extends B ? ", "C", " : D", false),
    (Place::Statement, "if (a) ", "x;", "", false),
    (Place::Statement, "for (;;) ", "x;", "", false),
    (Place::Statement, "while (a) ", "x;", "", false),
    (Place::Statement, "do ", "x;", " while (a);", false),
    (Place::Statement, "{", "x;", "}", false),
    (Place::Statement, "yield ", "1;", "", false),
];

/// Whether to read TSX, and the statements that nest a little it can draw from.
fn flat(tc: &TestCase) -> (bool, Vec<&'static str>) {
    let tsx = tc.draw(gs::booleans());
    (tsx, FLAT.iter().chain(if tsx { &TSX[..] } else { &TS[..] }).copied().collect())
}

/// Nesting drawn around a value, a type or a statement, among statements that nest a little,
/// fails the scan inside the nesting when it's deeper than the limit, and scans when it's shallow.
#[hegel::test(test_cases = 300)]
fn nesting_past_the_limit_fails_the_scan_where_it_does(tc: TestCase) {
    let (tsx, flat) = flat(&tc);
    let statements = || tc.draw(gs::vecs(gs::sampled_from(flat.clone())).max_size(4)).concat();
    let (before, after) = (statements(), statements());
    let nesting: Vec<_> = NESTING.iter().filter(|n| tsx || !n.4).copied().collect();
    let (place, open, inner, close, _) = tc.draw(gs::sampled_from(nesting));
    let deep = tc.draw(gs::booleans());
    let levels = if deep {
        gs::integers::<usize>().min_value(LIMIT + 1).max_value(2 * LIMIT)
    } else {
        gs::integers::<usize>().max_value(12)
    };
    let n = tc.draw(levels);
    let (head, tail) = place.around();
    let source = format!("{before}{head}{}{inner}{}{tail}{after}", open.repeat(n), close.repeat(n));

    let source_type = if tsx { SourceType::tsx() } else { SourceType::ts() };
    let scanned = scan(&source, source_type, &Scope::All.into());
    if !deep {
        scanned.unwrap_or_else(|e| panic!("{e:?}\n{source}"));
        return;
    }
    let error = scanned.unwrap_err();
    assert_eq!(error.message, format!("Nested more than {LIMIT} levels deep"));
    let opens = before.len() + head.len()..before.len() + head.len() + open.len() * n;
    assert!(opens.contains(&error.offset), "{place:?} {open:?}: {error:?}");
}

/// Statements that nest a little stay under the limit however many of them there are.
#[hegel::test(test_cases = 50)]
fn code_that_goes_on_long_stays_under_the_limit(tc: TestCase) {
    let (tsx, flat) = flat(&tc);
    let statements = tc.draw(gs::vecs(gs::sampled_from(flat)).min_size(1).max_size(8)).concat();
    let source = statements.repeat(2 * LIMIT);
    assert_eq!(too_deep(&source, if tsx { SourceType::tsx() } else { SourceType::ts() }), None);
}

/// JSX nested in attribute values opens two levels each time, its tag and the `{` in it, and the
/// scan fails at whichever of them passes the limit.
#[hegel::test(test_cases = 20)]
fn jsx_in_attributes_fails_where_it_passes_the_limit(tc: TestCase) {
    let parens = tc.draw(gs::integers::<usize>().max_value(3));
    let source = format!("{}{}", "(".repeat(parens), "<a b={".repeat(LIMIT));
    // The level past the limit, counted from the first tag, and where it opens.
    let past = LIMIT - parens;
    let at = parens + 6 * (past / 2) + if past.is_multiple_of(2) { 0 } else { 5 };
    assert_eq!(too_deep(&source, SourceType::tsx()), Some(at));
}

/// A keyword that can be a name, before a `/`, and a quote or `/` with no end on its line hide
/// none of the nesting after them.
#[hegel::test(test_cases = 50)]
fn a_name_or_an_unended_quote_hides_no_nesting(tc: TestCase) {
    let names =
        vec!["of", "as", "is", "satisfies", "keyof", "infer", "readonly", "unique", "asserts", "yield", "await"];
    let before = match tc.draw(gs::integers::<u8>().max_value(2)) {
        0 => format!("x = {} / ", tc.draw(gs::sampled_from(names))),
        1 => format!("x = {}", tc.draw(gs::sampled_from(vec!["'", "\"", "/"]))),
        _ => format!("x = /{}", tc.draw(gs::sampled_from(vec!["[/", "\\/"]))),
    };
    let open = tc.draw(gs::sampled_from(vec!["(", "[", "{"]));
    let source = format!("{before}{}", open.repeat(LIMIT + 1));
    let at = too_deep(&source, SourceType::ts());
    assert!(at.is_some_and(|at| at >= before.len()), "{source:.40}: {at:?}");
}

/// A file with more that could nest than the most stack docov asks for holds fails the scan at its
/// start, without parsing, whatever its tokens are.
#[hegel::test(test_cases = 5)]
fn a_file_that_could_nest_past_the_stack_fails_closed(tc: TestCase) {
    let token = tc.draw(gs::sampled_from(vec!["()", "[]", "{}", "``", "<a/>"]));
    let n = tc.draw(gs::integers::<usize>().min_value(2_000_000).max_value(2_100_000));
    let source = format!("x = [{}];\n", token.repeat(n));
    let error = scan(&source, SourceType::tsx(), &Scope::All.into()).unwrap_err();
    assert_eq!((error.offset, error.message.as_str()), (0, "Too large to parse safely"));
}

/// JSX nested in its children opens a level for each element, and the scan fails at the tag that
/// passes the limit.
#[hegel::test(test_cases = 20)]
fn jsx_children_fail_where_they_pass_the_limit(tc: TestCase) {
    let parens = tc.draw(gs::integers::<usize>().max_value(3));
    let source = format!("{}{}", "(".repeat(parens), "<a>".repeat(LIMIT + 1));
    assert_eq!(too_deep(&source, SourceType::tsx()), Some(parens + 3 * (LIMIT - parens)));
}

/// A closer with nothing of its kind open closes nothing, so it hides none of the nesting after it.
#[hegel::test(test_cases = 50)]
fn a_stray_closer_hides_no_nesting(tc: TestCase) {
    let strays = tc.draw(gs::vecs(gs::sampled_from(vec![")", "]", "}"])).min_size(1).max_size(8)).concat();
    let open = tc.draw(gs::sampled_from(vec!["(", "[", "{"]));
    let source = format!("{strays}{}", open.repeat(LIMIT + 1));
    assert_eq!(too_deep(&source, SourceType::ts()), Some(strays.len() + LIMIT));
}

/// A generator method's body yields wherever its `yield` is in a chain the parser builds in a
/// loop, the way `require-yields` reads it.
#[hegel::test(test_cases = 100)]
fn a_generator_yields_wherever_its_yield_is_in_a_chain(tc: TestCase) {
    let mut yields = false;
    let mut operand = || {
        let yields_here = tc.draw(gs::booleans());
        yields |= yields_here;
        if yields_here { "(yield 1)" } else { "a" }
    };
    let mut chain = operand().to_owned();
    for _ in 0..tc.draw(gs::integers::<usize>().max_value(8)) {
        chain = match tc.draw(gs::integers::<u8>().max_value(10)) {
            0 => format!("{chain} + {}", operand()),
            1 => format!("{chain} && {}", operand()),
            2 => format!("{chain}({})", operand()),
            3 => format!("{chain}[{}]", operand()),
            4 => format!("{chain}`${{{}}}`", operand()),
            5 => format!("{chain}.b"),
            6 => format!("{chain}.#p"),
            7 => format!("({chain} as T)"),
            8 => format!("({chain} satisfies T)"),
            9 => format!("{chain}!"),
            _ => format!("({chain})"),
        };
    }
    if tc.draw(gs::booleans()) {
        chain.push_str("<T>");
    }
    let source = format!("export class C {{\n  #p = 1;\n  /** Docs. */\n  *g() {{ {chain}; }}\n}}\n");

    let warn = check::Setting { level: check::Level::Warn, options: None };
    let checks = check::Checks::new([("require-yields", &warn)]).unwrap();
    let rules = Rules { checks: Some(Arc::new(checks)), ..Scope::All.into() };
    let items = scan(&source, SourceType::ts(), &rules).unwrap();
    let method = items.iter().find(|i| i.name == "C.g").unwrap();
    let found = method.facts.diagnostics.iter().any(|d| d.rule == "require-yields");
    assert_eq!(found, yields, "{source}");
}
