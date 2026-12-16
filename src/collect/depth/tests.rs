use std::{fs, path::Path};

use oxc_span::SourceType;

use super::{LIMIT, too_deep};
use crate::collect::{Error, Rules, scan_source};

/// `open` `n` times, then `inner`, then `close` `n` times.
fn nested(open: &str, inner: &str, close: &str, n: usize) -> String {
    format!("{}{inner}{}", open.repeat(n), close.repeat(n))
}

/// The inputs the scan fuzz target overflowed the stack on
/// (<https://github.com/cutenode/docov/issues/81>) fail the scan where they pass the limit.
#[test]
fn the_fuzzers_inputs_fail_the_scan_where_they_nest_too_deep() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/regressions/scan");
    let crashes = [
        ("crash-79ad28327d530712d6869f26de2d235256ba429e", 623),
        ("crash-7289daafe2775eb90d2d270ea058c9bf2c878874", 645),
    ];
    for (name, at) in crashes {
        let input = fs::read(dir.join(name)).unwrap();
        // The fuzz target reads the first byte as the language: `=` is TSX.
        let source = std::str::from_utf8(&input[1..]).unwrap();
        let error = scan_source(Path::new("a.tsx"), source, &Rules::default()).unwrap_err();
        let Error::Syntax { line, column, message, .. } = error else { panic!("{error}") };
        assert_eq!((line, column, message.as_str()), (1, at, "Nested more than 500 levels deep"), "{name}");
    }
}

#[test]
fn a_file_nests_as_deep_as_the_limit_and_no_deeper() {
    let ts = SourceType::ts();
    assert_eq!(too_deep(&nested("[", "", "]", LIMIT), ts), None);
    assert_eq!(too_deep(&nested("[", "", "]", LIMIT + 1), ts), Some(LIMIT));
    assert_eq!(too_deep(&format!("{};", nested("[", "", "]", LIMIT).repeat(3)), ts), None);
}

/// Each way to nest that the parser recurses for counts a level each time, so one past the limit
/// is too deep, inside the part that nests.
#[test]
fn every_way_to_nest_counts() {
    let (ts, tsx, js) = (SourceType::ts(), SourceType::tsx(), SourceType::cjs());
    let cases = [
        (ts, "(", "a", ")"),
        (ts, "{", "", "}"),
        (ts, "{a:", "1", "}"),
        (ts, "f(", "", ")"),
        (ts, "`${", "", "}`"),
        (ts, "!", "a", ""),
        (ts, "~", "a", ""),
        (ts, "- ", "a", ""),
        (ts, "+ ", "a", ""),
        (ts, "++", "a", ""),
        (ts, "[...", "a", "]"),
        (ts, "typeof ", "a", ""),
        (ts, "new ", "a", ""),
        (ts, "await ", "a", ""),
        (ts, "yield ", "a", ""),
        (ts, "a=", "1", ""),
        (ts, "a=>", "1", ""),
        (ts, "a?b:", "1", ""),
        (ts, "a**", "1", ""),
        (ts, "a:", "x", ""),
        (ts, "if(a)", "x", ""),
        (ts, "if(a){}else ", "{}", ""),
        (ts, "for(;;)", "x", ""),
        (ts, "while(a)", "x", ""),
        (ts, "do ", "x;", "while(a)"),
        (ts, "class extends ", "a", "{}"),
        (ts, "A<", "B", ">"),
        (ts, "keyof ", "A", ""),
        (ts, "()=>", "A", ""),
        (ts, "A extends B?C:", "D", ""),
        (tsx, "<a>", "", "</a>"),
        (tsx, "<a>{", "", "}</a>"),
        (tsx, "<a b={", "", "}/>"),
        (js, "with(a)", "x", ""),
    ];
    for (source_type, open, inner, close) in cases {
        let at = too_deep(&nested(open, inner, close, LIMIT + 1), source_type);
        assert!(at.is_some_and(|at| at < open.len() * (LIMIT + 1)), "{open}: {at:?}");
    }
}

/// Code that goes on long but doesn't nest stays under the limit however long it is: a prefix
/// operator ends with its operand, a chain with its statement, and brackets in strings, comments,
/// regexes and JSX text aren't code.
#[test]
fn what_ends_stops_counting() {
    let (ts, tsx) = (SourceType::ts(), SourceType::tsx());
    let long = LIMIT * 2;
    let cases = [
        (ts, format!("type A = {}B;", "typeof A | ".repeat(long))),
        (ts, format!("const a = {}b;", "!b && -c + ~d * new E() / ".repeat(long))),
        (ts, format!("const a = {}b;", "b instanceof C || ".repeat(long))),
        (ts, "if (a) {}".repeat(long)),
        (ts, "x = !a\n".repeat(long)),
        (ts, "x = a\n'b'\n".repeat(long)),
        (ts, "x = a; y = b\n".repeat(long)),
        (ts, "a < b;\n".repeat(long)),
        (ts, format!("switch (a) {{ {} }}", "case 1: ".repeat(long))),
        (ts, format!("const a = [{}];", "a ? b : c, ".repeat(long))),
        // Each `if` counts once, and the last one's `(` one more.
        (ts, format!("if (a) {{}}{}", " else if (a) {}".repeat(LIMIT - 2))),
        (ts, format!("const a = {}b;", "a ? b : ".repeat(LIMIT - 1))),
        (ts, "const s = '((', t = \"[[\", r = /[(/]\\(/, u = `((${a}[[`;\n".repeat(long)),
        (ts, "// ((\n/* [[\n */\n".repeat(long)),
        (tsx, format!("const a = <ul>{}</ul>;", "<li>(</li><li a=\"[\" b='(' />".repeat(long))),
    ];
    for (source_type, source) in cases {
        assert_eq!(too_deep(&source, source_type), None, "{}", &source[..80]);
    }
}

/// A `<` in TSX is a tag only where an operand starts, and TypeScript's `<T,>` and
/// `<T extends U>` are type parameters there.
#[test]
fn a_tsx_tag_is_where_jsx_starts() {
    let tsx = SourceType::tsx();
    for open in ["<T,>(x: T) => ", "<T extends U>(x: T) => "] {
        assert!(too_deep(&nested(open, "x", "", LIMIT + 1), tsx).is_some(), "{open}");
    }
    assert_eq!(too_deep(&"a < b ? c : d;\n".repeat(LIMIT * 2), tsx), None);
}
