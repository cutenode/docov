//! Properties of the stack a file parses on: it holds however deep a file nests, and a file that
//! could nest past the most it holds fails without being parsed.

use std::sync::Arc;

use docov::{Rules, Scope, check, scan};
use hegel::{TestCase, generators as gs};
use oxc_span::SourceType;

/// Statements around the nesting, valid TypeScript and TSX both.
const FLAT: [&str; 8] = [
    "x = typeof\u{a0}y;\u{2028}x = \u{540d}\u{524d}\u{feff};\n",
    "// a ((\n/* [[\n */\n",
    "x = '((' + `${y}` + /[(]/.source;\n",
    "x = y ** 2 % 3 & 4 | 5 ^ 6 && 7 || !8;\n",
    "if (y) {} else z();\n",
    "x = y < z ? f<Y>(z) : y.z?.w;\n",
    "@d class C { #p = 1; *g() { yield this.#p; } }\n",
    "type T = keyof A | readonly B[];\n",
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

/// Nesting drawn around a value, a type or a statement, thousands of levels deep among other
/// statements, scans: the stack it parses on holds it.
#[hegel::test(test_cases = 100)]
fn nesting_however_deep_scans(tc: TestCase) {
    let tsx = tc.draw(gs::booleans());
    let statements = || tc.draw(gs::vecs(gs::sampled_from(FLAT.to_vec())).max_size(4)).concat();
    let (before, after) = (statements(), statements());
    let nesting: Vec<_> = NESTING.iter().filter(|n| tsx || !n.4).copied().collect();
    let (place, open, inner, close, _) = tc.draw(gs::sampled_from(nesting));
    let n = tc.draw(gs::integers::<usize>().max_value(3_000));
    let (head, tail) = place.around();
    let source = format!("{before}{head}{}{inner}{}{tail}{after}", open.repeat(n), close.repeat(n));

    let source_type = if tsx { SourceType::tsx() } else { SourceType::ts() };
    scan(&source, source_type, &Scope::All.into()).unwrap_or_else(|e| panic!("{e:?}\n{source:.200}"));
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
