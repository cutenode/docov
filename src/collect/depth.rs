//! How deeply a file nests, and a stack deep enough for it.
//!
//! oxc's parser recurses once for each level a file nests and has no limit of its own
//! (<https://github.com/oxc-project/oxc/issues/21953>), so a file nested a few thousand levels deep
//! overflows a thread's usual stack and aborts the process. [`on_stack`] parses on a stack that
//! holds the deepest the file could nest, read from its bytes alone, so nothing it reads wrong
//! about the file can overflow it. That's what keeps a file from aborting docov. [`too_deep`]
//! reads the file first, without recursing, so a file nested past [`LIMIT`] fails the scan with an
//! error where it does, before the parser spends that stack.
//!
//! [`too_deep`] reads tokens and doesn't parse, so it counts what can nest: each bracket, template,
//! JSX element and `<` that's open, the prefix operators (`!`, `typeof`, `new`, …) before an
//! operand, and the right-associative operators and statement keywords (`=`, `=>`, `?`, `if`, …)
//! since the last `,`, `;`, or line break that ends a statement. Where a token could be read two
//! ways, it takes the one that counts more when it can, but a guess can still be wrong, as a `/`
//! after a `}` can be, and then only the error it gives changes.

use std::thread;

use oxc_span::SourceType;

/// The most levels a file can nest. Real code stays far below it.
pub const LIMIT: usize = 500;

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
/// mermaid needs 5.3 GiB.
const MAX_STACK: usize = 8 << 30;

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

/// Runs `parse`, which parses `source` and walks what it finds, on a thread whose stack holds
/// however deep `source` can nest. `None` when that's more than 8 GiB, or more than the
/// system gives a thread.
pub fn on_stack<T: Send>(source: &str, parse: impl FnOnce() -> T + Send) -> Option<T> {
    let size = stack_for(source);
    thread::scope(|scope| {
        let spawn = || thread::Builder::new().stack_size(size).spawn_scoped(scope, parse).ok();
        let parser = (size <= MAX_STACK).then(spawn).flatten()?;
        Some(parser.join().expect("the parser doesn't panic"))
    })
}

/// The offset in `source` where it nests deeper than [`LIMIT`], if it does.
pub fn too_deep(source: &str, source_type: SourceType) -> Option<usize> {
    let mut depth = Depth {
        source,
        bytes: source.as_bytes(),
        at: 0,
        jsx: source_type.is_jsx(),
        open: Vec::new(),
        base: 0,
        chain: Chain::default(),
        operand: false,
        dot: false,
        header: false,
        before: None,
        newline: false,
    };
    depth.read().err()
}

/// What's open.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Open {
    /// The `(` after `if`, `for`, `while` or `with`. A `/` after its `)` starts a regex.
    Header,
    Paren,
    Bracket,
    Brace,
    /// A `<` of type arguments, or one that compares: a `>`, a `;` or a closing bracket ends it.
    Angle,
    /// A template's text.
    Template,
    /// A template's `${`.
    Substitution,
    /// A JSX element's opening tag.
    Tag,
    /// A JSX element's children.
    Children,
    /// A `(` or `[` in JSX text. oxc reads it as text, but if this read the tag wrong, it's code.
    Text,
}

/// The levels the tokens since the last `,`, `;` or statement end add, inside what's open.
#[derive(Clone, Copy, Default)]
struct Chain {
    levels: usize,
    /// How many of them are prefix operators before an operand, which end with it: a binary
    /// operator after it takes them off.
    prefixes: usize,
    /// The `?`s waiting for their `:`, which adds no level of its own. Any other `:` ends a label,
    /// which does.
    questions: usize,
}

struct Level {
    open: Open,
    /// The chain where it opened, which goes on when it closes.
    chain: Chain,
}

struct Depth<'s> {
    source: &'s str,
    bytes: &'s [u8],
    at: usize,
    jsx: bool,
    open: Vec<Level>,
    /// The levels `open` adds up to: one for each, and the chain each opened in.
    base: usize,
    chain: Chain,
    /// Whether the last token ends an operand: a `/` after it divides, and a `<` compares.
    operand: bool,
    /// Whether the last token was a `.`, which makes a keyword after it a property's name.
    dot: bool,
    /// Whether the last token was `if`, `for`, `while` or `with`.
    header: bool,
    /// The chain before the last `;`, which an `else` or `while` after it goes on.
    before: Option<Chain>,
    /// Whether a line break came since the last token, or the last token closed a block: either
    /// ends a statement when what comes next can't go on with it.
    newline: bool,
}

/// Keywords that nest the operand after them.
const PREFIXES: [&[u8]; 9] =
    [b"typeof", b"void", b"delete", b"await", b"new", b"keyof", b"readonly", b"unique", b"infer"];

/// Keywords that nest everything after them in the statement. (`else if` nests once, for its `if`.)
const CHAIN: [&[u8]; 8] = [b"yield", b"asserts", b"if", b"for", b"while", b"with", b"do", b"extends"];

/// Words between two operands, like a binary operator. They go on with the statement before them
/// across a line break.
const BINARY: [&[u8]; 7] = [b"in", b"of", b"instanceof", b"as", b"satisfies", b"extends", b"is"];

/// Other keywords an operand comes after.
const OPERATORS: [&[u8]; 5] = [b"return", b"throw", b"case", b"default", b"else"];

/// The keywords above that can be names too (`let of = 1`), or are only types' keywords.
const NAMES: [&[u8]; 11] =
    [b"of", b"as", b"satisfies", b"is", b"keyof", b"readonly", b"unique", b"infer", b"asserts", b"yield", b"await"];

/// Other words that go on with the statement before them across a line break.
const CONTINUES: [&[u8]; 5] = [b"else", b"while", b"catch", b"finally", b"implements"];

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$' | b'\\' | b'#' | b'@') || byte >= 0x80
}

impl Depth<'_> {
    fn read(&mut self) -> Result<(), usize> {
        while let Some(&byte) = self.bytes.get(self.at) {
            match self.open.last().map(|level| level.open) {
                Some(Open::Template) => self.template(byte)?,
                Some(Open::Tag) => self.tag(byte)?,
                Some(Open::Children | Open::Text) => self.children(byte)?,
                _ => self.code(byte)?,
            }
        }
        Ok(())
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.at + ahead).copied()
    }

    /// The length of the whitespace past ASCII at `at`, as JavaScript reads it (`\u{a0}`, `\u{feff}`,
    /// `\u{2028}`, …), and whether it ends a line, when there's some.
    fn space(&self, at: usize) -> Option<(usize, bool)> {
        let c = self.source.get(at..).and_then(|rest| rest.chars().next())?;
        let space = !c.is_ascii() && (c.is_whitespace() || c == '\u{feff}');
        space.then(|| (c.len_utf8(), matches!(c, '\u{2028}' | '\u{2029}')))
    }

    fn top_is(&self, open: Open) -> bool {
        self.open.last().is_some_and(|level| level.open == open)
    }

    fn push(&mut self, open: Open) -> Result<(), usize> {
        self.base += 1 + self.chain.levels;
        self.open.push(Level { open, chain: std::mem::take(&mut self.chain) });
        self.check()
    }

    /// Closes the innermost level. Each caller has checked that one is open.
    fn pop(&mut self) {
        let level = self.open.pop().expect("a level is open");
        self.base -= 1 + level.chain.levels;
        self.chain = level.chain;
    }

    /// Adds a level, for a prefix operator or not.
    fn count(&mut self, prefix: bool) -> Result<(), usize> {
        self.chain.levels += 1;
        self.chain.prefixes += usize::from(prefix);
        self.check()
    }

    /// Fails at the token just read if that's past the limit.
    fn check(&self) -> Result<(), usize> {
        if self.base + self.chain.levels > LIMIT { Err(self.at - 1) } else { Ok(()) }
    }

    fn template(&mut self, byte: u8) -> Result<(), usize> {
        self.at += 1;
        match byte {
            b'`' => {
                self.pop();
                self.operand = true;
            }
            b'\\' => self.at += 1,
            b'$' if self.peek(0) == Some(b'{') => {
                self.at += 1;
                self.operand = false;
                self.push(Open::Substitution)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Makes the open tag something else.
    fn retag(&mut self, open: Open) {
        self.open.last_mut().expect("a tag is open").open = open;
    }

    fn tag(&mut self, byte: u8) -> Result<(), usize> {
        let start = self.at;
        self.at += 1;
        match byte {
            b'>' => self.retag(Open::Children),
            b'/' if self.peek(0) == Some(b'>') => {
                self.at += 1;
                self.pop();
                self.operand = true;
            }
            b'{' => {
                self.operand = false;
                return self.push(Open::Brace);
            }
            b'"' | b'\'' => {
                let end = self.bytes[self.at..].iter().position(|&b| b == byte);
                self.at = end.map_or(self.bytes.len(), |end| self.at + end + 1);
            }
            // A JSX tag has no `,` or `extends`: TypeScript's `<T,>` and `<T extends U>` are type
            // parameters, so they're read again as code.
            b',' => {
                self.retag(Open::Angle);
                self.at = start;
            }
            _ if is_word(byte) => {
                while self.peek(0).is_some_and(is_word) {
                    self.at += 1;
                }
                if &self.bytes[start..self.at] == b"extends" {
                    self.retag(Open::Angle);
                    self.at = start;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn children(&mut self, byte: u8) -> Result<(), usize> {
        self.at += 1;
        match byte {
            b'{' => {
                self.operand = false;
                self.push(Open::Brace)
            }
            b'<' if self.peek(0) == Some(b'/') => {
                let end = self.bytes[self.at..].iter().position(|&b| b == b'>');
                self.at = end.map_or(self.bytes.len(), |end| self.at + end + 1);
                while self.top_is(Open::Text) {
                    self.pop();
                }
                self.pop();
                self.operand = true;
                Ok(())
            }
            b'<' => self.push(Open::Tag),
            b'(' | b'[' => self.push(Open::Text),
            b')' | b']' if self.top_is(Open::Text) => {
                self.pop();
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn code(&mut self, byte: u8) -> Result<(), usize> {
        if byte >= 0x80
            && let Some((len, line)) = self.space(self.at)
        {
            self.at += len;
            self.newline |= line;
            return Ok(());
        }
        let next = self.peek(1);
        match (byte, next) {
            (b'\n', _) => self.newline = true,
            (b' ' | b'\t' | b'\r', _) => {}
            (b'/', Some(b'/')) => {
                let end = self.bytes[self.at..].iter().position(|&b| b == b'\n');
                self.at = end.map_or(self.bytes.len(), |end| self.at + end);
                return Ok(());
            }
            (b'/', Some(b'*')) => {
                let rest = &self.bytes[self.at + 2..];
                let end = rest.windows(2).position(|pair| pair == b"*/").map_or(rest.len(), |end| end + 2);
                self.newline |= rest[..end].contains(&b'\n');
                self.at += 2 + end;
                return Ok(());
            }
            _ => return self.token(byte, next),
        }
        self.at += 1;
        Ok(())
    }

    fn token(&mut self, byte: u8, next: Option<u8>) -> Result<(), usize> {
        let start = self.at;
        let operand = std::mem::take(&mut self.operand);
        // After an operand, a line break ends the statement unless what follows goes on with it.
        let ends = std::mem::take(&mut self.newline) && operand;
        let (dot, header, before) =
            (std::mem::take(&mut self.dot), std::mem::take(&mut self.header), self.before.take());
        if ends && matches!(byte, b'\'' | b'"' | b'!' | b'~') {
            self.chain = Chain::default();
        }
        // A binary operator after an operand ends the prefix operators before it.
        let binary = operand
            && match byte {
                b'+' | b'-' => next != Some(byte),
                b'!' => next == Some(b'='),
                b'=' | b'*' | b'/' | b'%' | b'&' | b'|' | b'^' | b'?' | b':' | b'>' => true,
                _ => false,
            };
        if binary {
            self.chain.levels -= std::mem::take(&mut self.chain.prefixes);
        }
        self.at += 1;
        match byte {
            b'(' if header => return self.push(Open::Header),
            b'(' => return self.push(Open::Paren),
            b'[' => return self.push(Open::Bracket),
            b'{' => return self.push(Open::Brace),
            b')' | b']' | b'}' => {
                self.operand = !self.close(byte);
                // Minified code has no line break between a block and the statement after it.
                self.newline = byte == b'}';
            }
            b'\'' | b'"' => self.operand = self.quoted(byte, true),
            b'`' => return self.push(Open::Template),
            b'/' if !operand => self.operand = self.quoted(b'/', false),
            b'<' if matches!(next, Some(b'<' | b'=')) => self.at += 1,
            b'<' => {
                let tag = self.jsx && !operand && next.is_some_and(|b| b == b'>' || is_word(b));
                return self.push(if tag { Open::Tag } else { Open::Angle });
            }
            b'>' if self.top_is(Open::Angle) => {
                self.pop();
                self.operand = true;
            }
            b'=' if next == Some(b'>') => {
                self.at += 1;
                return self.count(false);
            }
            b'=' | b'!' if next == Some(b'=') => {
                while self.peek(0) == Some(b'=') {
                    self.at += 1;
                }
            }
            // After an operand on the same line, `!` is TypeScript's non-null assertion.
            b'!' if operand && !ends => self.operand = true,
            b'+' | b'-' if next == Some(byte) => {
                self.at += 1;
                // Postfix after an operand, prefix otherwise.
                self.operand = operand;
                if !operand {
                    return self.count(true);
                }
            }
            b'+' | b'-' if operand => {}
            b'*' if next == Some(b'*') => {
                self.at += 1;
                return self.count(false);
            }
            b'.' if next == Some(b'.') && self.peek(1) == Some(b'.') => {
                self.at += 2;
                return self.count(true);
            }
            b'.' if operand || !next.is_some_and(|b| b.is_ascii_digit()) => self.dot = true,
            b',' => self.chain = Chain::default(),
            b';' => {
                while self.top_is(Open::Angle) {
                    self.pop();
                }
                self.before = Some(std::mem::take(&mut self.chain));
            }
            b'?' => {
                self.chain.questions += 1;
                return self.count(false);
            }
            b':' if self.chain.questions > 0 => self.chain.questions -= 1,
            b'=' | b':' => return self.count(false),
            b'!' | b'+' | b'-' | b'~' => return self.count(true),
            _ if is_word(byte) || byte == b'.' => self.word(start, operand, ends, dot, before)?,
            _ => {}
        }
        Ok(())
    }

    /// Closes the bracket `byte` closes, and the `<`s inside it. Whether that was a header's `(`.
    fn close(&mut self, byte: u8) -> bool {
        while self.top_is(Open::Angle) {
            self.pop();
        }
        let open = self.open.last().map(|level| level.open);
        let closes = match byte {
            b')' => matches!(open, Some(Open::Paren | Open::Header)),
            b']' => open == Some(Open::Bracket),
            _ => matches!(open, Some(Open::Brace | Open::Substitution)),
        };
        if closes {
            self.pop();
        }
        closes && open == Some(Open::Header)
    }

    /// Reads a string, or a regex, to its end on this line. Whether it found one: if not, its
    /// opening `quote` was something else, and what follows is code.
    fn quoted(&mut self, quote: u8, string: bool) -> bool {
        let mut class = false;
        let mut at = self.at;
        loop {
            match self.bytes.get(at) {
                None | Some(b'\n') => return false,
                Some(b'\\') => at += 1,
                Some(b'[') if !string => class = true,
                Some(b']') => class = false,
                Some(&b) if b == quote && !class => break,
                _ => {}
            }
            at += 1;
        }
        self.at = at + 1;
        true
    }

    /// Reads the word at `start`: a name, a number or a keyword.
    fn word(&mut self, start: usize, operand: bool, ends: bool, dot: bool, before: Option<Chain>) -> Result<(), usize> {
        let digits = self.bytes[start].is_ascii_digit();
        while self
            .peek(0)
            .is_some_and(|b| is_word(b) && (b < 0x80 || self.space(self.at).is_none()) || b == b'.' && digits)
        {
            self.at += 1;
        }
        self.operand = true;
        let word = &self.bytes[start..self.at];
        if dot {
            return Ok(());
        }
        let binary = BINARY.contains(&word);
        if ends && !binary && !CONTINUES.contains(&word) {
            self.chain = Chain::default();
        }
        if operand && binary {
            self.chain.levels -= std::mem::take(&mut self.chain.prefixes);
        }
        if let Some(chain) = before.filter(|_| word == b"else" || word == b"while") {
            self.chain = chain;
        }
        if word == b"case" || word == b"default" {
            self.chain = Chain::default();
        }
        let (prefix, chain) = (PREFIXES.contains(&word), CHAIN.contains(&word));
        // An operand comes after a keyword, unless the keyword can be a name too: then a `/` after
        // it divides, which reads what follows as code, and so counts it.
        let keyword = binary || prefix || chain || OPERATORS.contains(&word);
        self.operand = !keyword || NAMES.contains(&word);
        if prefix || chain {
            self.header = matches!(word, b"if" | b"for" | b"while" | b"with");
            return self.count(prefix);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
