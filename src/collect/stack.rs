//! A stack deep enough to parse a file on, however it nests.
//!
//! oxc's parser recurses once for each level a file nests and has no limit of its own
//! (<https://github.com/oxc-project/oxc/issues/21953>), so a file nested a few thousand levels deep
//! overflows a thread's usual stack and aborts the process. [`on_stack`] parses on a stack that
//! holds the deepest the file could nest, read from its bytes alone, so nothing about how they'd
//! be read can overflow it.

use std::{cell::Cell, thread};

/// The stack the parser takes for a level of nesting, charged to the bytes that begin it.
///
/// Every level the parser recurses for begins at a token. A punctuator that can begin one is
/// charged by its kind below. Otherwise it's a keyword (`new new X`, `do do x;`, `typeof`, `await`,
/// `yield`, …), which takes 2 bytes or more, each charged `byte` at the least, however it's spelled
/// or whatever separates it: ASCII whitespace is the only byte charged nothing, and it begins
/// nothing. An identifier, a literal, a string, a comment, and the other punctuators (`)`, `,`, `;`,
/// `/`, …) begin no level, and paying for them too keeps the sum from depending on how the bytes
/// are read.
struct Costs {
    /// `(`, `[`, `{` and `` ` ``.
    open: usize,
    /// `<`, of type arguments, a JSX tag or a type assertion.
    angle: usize,
    /// `!`, `~`, `+`, `-`, `=`, `?`, `:` and `*`: prefix and right-associative operators, and labels.
    operator: usize,
    /// `.`, of which a namespace's dotted name nests one level each.
    dot: usize,
    /// Any other byte but ASCII whitespace: half a keyword's level at the least.
    byte: usize,
}

/// Twice and more the most each has taken in a release build (1.5 KiB for a tuple type's `[`, 1.3 KiB
/// for a `<`, 0.7 KiB for an operator, 0.25 KiB for a `.`, 0.6 KiB for `do`'s level), and in a debug
/// build or under the fuzz targets' sanitizer (6 KiB, 4 KiB, 3.6 KiB, 0.5 KiB, 2.3 KiB for `new`'s).
const COSTS: Costs = if cfg!(any(debug_assertions, fuzzing)) {
    Costs { open: 12 << 10, angle: 8 << 10, operator: 6 << 10, dot: 2 << 10, byte: 1536 }
} else {
    Costs { open: 4 << 10, angle: 3 << 10, operator: 2 << 10, dot: 1 << 10, byte: 768 }
};

/// The most stack [`on_stack`] asks for. A thread reserves it as address space, and the parser
/// only uses what it reaches. It holds the largest files in node_modules: 5.5 MB of minified
/// mermaid needs 5.3 GiB. Under the fuzz targets it's 512 MiB: oxc takes time that grows with the
/// square of how deep parentheses nest (39,000 levels take 3 seconds under the sanitizer), and
/// libFuzzer stops a target after 10 seconds or 2 GiB.
const MAX_STACK: usize = if cfg!(fuzzing) { 512 << 20 } else { 8 << 30 };

/// The stack docov's threads that scan files have, as address space they reserve: enough for all
/// but the largest files, which then need no thread of their own.
pub const SCANNING_STACK: usize = 256 << 20;

thread_local! {
    /// The stack this thread has, when docov made it to scan on, or 0.
    static STACK: Cell<usize> = const { Cell::new(0) };
}

/// Notes that this thread, which docov made to scan on, has [`SCANNING_STACK`] of stack, little
/// of it used yet.
pub fn scans_here() {
    STACK.set(SCANNING_STACK);
}

/// The stack the parser can take on `source` at the most, however it nests, from its bytes alone,
/// on top of 1 MiB for the walks after it.
fn stack_for(source: &str) -> usize {
    let costs = source.bytes().map(|byte| match byte {
        b' ' | b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c' => 0,
        b'(' | b'[' | b'{' | b'`' => COSTS.open,
        b'<' => COSTS.angle,
        b'!' | b'~' | b'+' | b'-' | b'=' | b'?' | b':' | b'*' => COSTS.operator,
        b'.' => COSTS.dot,
        _ => COSTS.byte,
    });
    costs.fold(1 << 20, usize::saturating_add)
}

/// Runs `parse`, which parses `source` and walks what it finds, on a stack that holds however deep
/// `source` can nest: this thread's, when it's a thread docov made to scan on and that's enough,
/// or a thread's of its own. `None` when that's more than the most it asks for, or more than the
/// system gives a thread.
pub fn on_stack<T: Send>(source: &str, parse: impl FnOnce() -> T + Send) -> Option<T> {
    // 1 MiB for what's already on this thread's stack.
    let size = stack_for(source);
    if size + (1 << 20) <= STACK.get() {
        return Some(parse());
    }
    thread::scope(|scope| {
        let spawn = || thread::Builder::new().stack_size(size).spawn_scoped(scope, parse).ok();
        let parser = (size <= MAX_STACK).then(spawn).flatten()?;
        Some(parser.join().expect("the parser doesn't panic"))
    })
}

#[cfg(test)]
mod tests;
