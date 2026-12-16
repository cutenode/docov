use std::{fs, path::Path};

use oxc_span::SourceType;

use crate::collect::{Error, Rules, scan, scan_source};

/// `open` `n` times, then `inner`, then `close` `n` times.
fn nested(open: &str, inner: &str, close: &str, n: usize) -> String {
    format!("{}{inner}{}", open.repeat(n), close.repeat(n))
}

/// The inputs the scan fuzz target overflowed the stack on
/// (<https://github.com/cutenode/docov/issues/81>) parse, and fail only as the syntax errors they are.
#[test]
fn the_fuzzers_inputs_fail_only_as_syntax_errors() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/regressions/scan");
    let crashes = [
        ("crash-79ad28327d530712d6869f26de2d235256ba429e", 12),
        ("crash-7289daafe2775eb90d2d270ea058c9bf2c878874", 19),
    ];
    for (name, at) in crashes {
        let input = fs::read(dir.join(name)).unwrap();
        // The fuzz target reads the first byte as the language: `=` is TSX.
        let source = std::str::from_utf8(&input[1..]).unwrap();
        let error = scan_source(Path::new("a.tsx"), source, &Rules::default()).unwrap_err();
        let Error::Syntax { line, column, message, .. } = error else { panic!("{error}") };
        assert_eq!((line, column, message.as_str()), (1, at, "Invalid Unicode escape sequence"), "{name}");
    }
}

/// Each way to nest that the parser recurses for, thousands of levels deep, parses on a stack that
/// holds it: none overflows, and none is too large for one.
#[test]
fn every_way_to_nest_parses() {
    let (ts, tsx, js) = (SourceType::ts(), SourceType::tsx(), SourceType::cjs());
    let cases = [
        (ts, "export const a = ", "(", "a", ")"),
        (ts, "export const a = ", "{a:", "1", "}"),
        (ts, "export const a = ", "f(", "", ")"),
        (ts, "export const a = ", "`${", "", "}`"),
        (ts, "export const a = ", "!", "a", ""),
        (ts, "export const a = ", "typeof ", "a", ""),
        (ts, "export const a = ", "new\u{a0}", "A", ""),
        (ts, "export const a = ", "a=", "1", ""),
        (ts, "export const a = ", "a=>", "1", ""),
        (ts, "export const a = ", "a?b:", "1", ""),
        (ts, "export function f() ", "{", "", "}"),
        (ts, "export function f() {", "if(a){}else ", "{}", "}"),
        (ts, "export function f() {", "do ", "x;", "while(a)}"),
        (ts, "export function* g() {", "yield ", "1", "}"),
        (ts, "export async function g() {", "await ", "1", "}"),
        (ts, "export const a = ", "class extends ", "a", "{}"),
        (ts, "export type A = ", "[", "", "]"),
        (ts, "export type A = ", "B<", "C", ">"),
        (ts, "export type A = ", "keyof ", "A", ""),
        (ts, "export declare namespace a", ".a", "{}", ""),
        (tsx, "export const a = ", "<a>", "", "</a>"),
        (tsx, "export const a = ", "<a b={", "1", "}/>"),
        // After a `}`, a `/` starts a regex, and the quote in it is no string.
        (js, "function f() {}\n/'/; x = ", "(", "1", "); '';"),
    ];
    for (source_type, head, open, inner, close) in cases {
        let source = format!("{head}{}", nested(open, inner, close, 5_000));
        let error = scan(&source, source_type, &Rules::default()).err();
        assert!(error.as_ref().is_none_or(|e| e.message != "Too large to parse safely"), "{open}: {error:?}");
    }
}

/// A real file nested 15,000 levels deep, like Bun's `lots-of-for-loop.js`
/// (<https://github.com/oxc-project/oxc/issues/21953>), parses.
#[test]
fn fifteen_thousand_nested_loops_parse() {
    let source = format!("let counter = 0;\n{}counter++;\n", "for (let i = 0; i < 1; i++) ".repeat(15_000));
    assert_eq!(scan(&source, SourceType::cjs(), &Rules::default()).unwrap(), []);
}

/// A file that could nest deeper than the most stack docov asks for fails, naming the file,
/// without being parsed.
#[test]
fn a_file_that_could_nest_past_the_stack_fails_closed() {
    let source = nested("(", "1", ")", 2_000_000);
    let error = scan_source(Path::new("deep.js"), &source, &Rules::default()).unwrap_err();
    assert_eq!(error.to_string(), "deep.js:1:1: Too large to parse safely");
}
