//! What an item's JSDoc block says, read with oxc_jsdoc.

use std::sync::LazyLock;

use oxc_jsdoc::{JSDoc, JSDocTag, parser::jsdoc_parts::JSDocTagTypeNamePart};
use regex::Regex;

use super::Kind;
use crate::feature::access::Access;

/// Whether `doc` describes its item: it has text before its first tag, a tag that stands in for
/// that (`@description`, `@desc`, `@summary`, a class's `@classdesc`, each with text), or it
/// [inherits] its docs.
pub(super) fn describes(doc: &JSDoc, kind: Kind) -> bool {
    !doc.comment().parsed().is_empty()
        || inherits(doc)
        || doc.tags().iter().any(|tag| {
            let name = tag.kind.parsed();
            let describing =
                matches!(name, "description" | "desc" | "summary") || (name == "classdesc" && kind == Kind::Class);
            describing && !tag.comment().parsed().is_empty()
        })
}

/// TSDoc's inline `{@inheritDoc}` or `{@inheritDoc Ref}`, in any case, as the block tag is.
static INLINE_INHERIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\{@inheritdoc[\s}]").expect("a valid regex"));

/// Whether `doc` inherits its docs: it has an `@inheritdoc` tag (in any case), or TSDoc's inline
/// `{@inheritDoc}` or `{@inheritDoc Ref}` in its description or a tag's text, unless that's
/// [literal].
pub(crate) fn inherits(doc: &JSDoc) -> bool {
    let inline = |text: String| INLINE_INHERIT.find_iter(&text).any(|tag| !literal(&text, tag.start()));
    inline(doc.comment().parsed())
        || doc
            .tags()
            .iter()
            .any(|tag| tag.kind.parsed().eq_ignore_ascii_case("inheritdoc") || inline(tag.comment().parsed()))
}

/// Whether the inline tag that starts at byte `at` of `text` is an example of its syntax, not a
/// tag: escaped (`\{@link}`), or in a code span on its line.
pub(crate) fn literal(text: &str, at: usize) -> bool {
    let line = &text[text[..at].rfind('\n').map_or(0, |i| i + 1)..at];
    line.ends_with('\\') || line.matches('`').count() % 2 == 1
}

/// `text`, a tag's description, past the `-` TSDoc writes between a name and its description
/// (`@param x - The x.`), which JSDoc allows too. A `-` alone is no description, and one with no
/// space after it (`-1`) is part of the text.
pub(crate) fn past_hyphen(text: &str) -> &str {
    let rest = text.strip_prefix('-').filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace));
    rest.map_or(text, str::trim_start)
}

/// Whether `doc` is a stub nobody has filled in, as `--fix` writes them: its description is just
/// `TODO`. Its tags, a stub's empty `@param`s included, don't make it docs.
pub(crate) fn placeholder(doc: &JSDoc) -> bool {
    doc.comment().parsed() == "TODO"
}

/// The tags that make a block about its file.
const FILE_TAGS: [&str; 5] = ["file", "fileoverview", "overview", "module", "packageDocumentation"];

/// Whether `doc` is about its file, and if it is, whether it says something: a description, or
/// text on one of its file tags, unless it's a [placeholder].
pub(super) fn file(doc: &JSDoc) -> Option<bool> {
    let tags: Vec<_> = doc.tags().iter().filter(|tag| FILE_TAGS.contains(&tag.kind.parsed())).collect();
    let text = !doc.comment().parsed().is_empty() || tags.iter().any(|tag| !tag.comment().parsed().is_empty());
    let text = text && !placeholder(doc);
    (!tags.is_empty()).then_some(text)
}

/// The type `doc` declares with its first `@typedef` or `@callback`, if that names one, and
/// whether it's described: a description, or text after the name, unless it's a [placeholder].
pub(super) fn declared_type(doc: &JSDoc) -> Option<(String, bool)> {
    let (name, text) = declares(doc)?;
    let described = !doc.comment().parsed().is_empty() || !text.is_empty();
    Some((name.to_owned(), described && !placeholder(doc)))
}

/// The name of the type `doc` declares, as [`declared_type`] finds it.
pub(super) fn declared_name<'a>(doc: &JSDoc<'a>) -> Option<&'a str> {
    declares(doc).map(|(name, _)| name)
}

/// The name and text of `doc`'s first `@typedef` or `@callback`, if that names a type.
fn declares<'a>(doc: &JSDoc<'a>) -> Option<(&'a str, String)> {
    let tag = doc.tags().iter().find(|tag| matches!(tag.kind.parsed(), "typedef" | "callback"))?;
    let (_, name, text) = tag.type_name_comment();
    Some((name?.parsed(), text.parsed()))
}

/// Whether `doc` has a `@property` (or `@prop`) named `name`.
pub(super) fn lists(doc: &JSDoc, name: &str) -> bool {
    let properties = doc.tags().iter().filter(|tag| matches!(tag.kind.parsed(), "property" | "prop"));
    properties.filter_map(|tag| tag.type_name_comment().1).any(|named| named.parsed() == name)
}

/// How many of the release tags `@public`, `@beta`, `@alpha` and `@internal` `doc` has.
pub(super) fn release_tags(doc: &JSDoc) -> usize {
    ["public", "beta", "alpha", "internal"].iter().filter(|tag| has_tag(doc, tag)).count()
}

/// Whether each of `doc`'s `@param` tags (or `@arg`, or `@argument`) has a `{type}`, and so do
/// its `@returns` (or `@return`).
pub(super) fn typed(doc: &JSDoc) -> bool {
    let typing = doc
        .tags()
        .iter()
        .filter(|tag| matches!(tag.kind.parsed(), "param" | "arg" | "argument" | "returns" | "return"));
    typing.into_iter().all(|tag| tag.r#type().is_some())
}

/// Whether `doc` has the tag `name` (without its `@`).
pub(crate) fn has_tag(doc: &JSDoc, name: &str) -> bool {
    doc.tags().iter().any(|tag| tag.kind.parsed() == name)
}

/// The text of `doc`'s first `name` tag (without its `@`), if it has one with text.
pub(super) fn text(doc: &JSDoc, name: &str) -> Option<String> {
    let tag = doc.tags().iter().find(|tag| tag.kind.parsed() == name)?;
    Some(tag.comment().parsed()).filter(|text| !text.is_empty())
}

/// Whether each of `params` (a parameter's name, or `None` for a destructured one) has a matching
/// `@param` in `doc`, as [`undocumented`] finds them.
pub(super) fn documents(doc: Option<&JSDoc>, params: &[Option<&str>]) -> bool {
    undocumented(doc, params).next().is_none()
}

/// Each of `params` (a parameter's name, or `None` for a destructured one) with no matching
/// `@param` in `doc`, and its place: a match has its name, or for a destructured one, is at its
/// place. A dotted name (`@param options.a`) documents a part of a parameter, not one of its own.
pub(crate) fn undocumented<'p>(
    doc: Option<&JSDoc>,
    params: &'p [Option<&'p str>],
) -> impl Iterator<Item = (usize, Option<&'p str>)> {
    let names: Vec<&str> = doc.map_or_else(Vec::new, |doc| {
        param_names(doc).map(|(name, _)| name).filter(|name| !name.contains('.')).collect()
    });
    let documented =
        move |(i, param): &(usize, &Option<&str>)| param.map_or(*i < names.len(), |param| names.contains(&param));
    params.iter().enumerate().filter(move |p| !documented(p)).map(|(i, param)| (i, *param))
}

/// The name of each of `doc`'s `@param` tags (or `@arg`, or `@argument`) that has one, and where
/// the name starts.
pub(crate) fn param_names<'a>(doc: &JSDoc<'a>) -> impl Iterator<Item = (&'a str, u32)> {
    let tags = doc.tags().iter().filter(|tag| matches!(tag.kind.parsed(), "param" | "arg" | "argument"));
    tags.filter_map(name).map(|name| (name.parsed(), name.span.start))
}

/// The name a tag like `@param` gives, past its type, if it gives one. oxc_jsdoc finds it on the
/// tag's line or, past the `*` that starts it, the next one, as eslint-plugin-jsdoc does. A second
/// `*` there (`@param\n * * x`) still comes back as the name, and isn't one.
pub(crate) fn name<'a>(tag: &JSDocTag<'a>) -> Option<JSDocTagTypeNamePart<'a>> {
    tag.type_name_comment().1.filter(|name| name.parsed() != "*")
}

/// The access level `doc`'s first access tag gives: `@public`, `@protected`, `@package`,
/// `@private`, or `@access` with one of those.
pub(super) fn access(doc: &JSDoc) -> Option<Access> {
    doc.tags().iter().find_map(|tag| match tag.kind.parsed() {
        "access" => level(tag.comment().parsed().split_whitespace().next().unwrap_or_default()),
        name => level(name),
    })
}

fn level(name: &str) -> Option<Access> {
    match name {
        "public" => Some(Access::Public),
        "protected" => Some(Access::Protected),
        "package" => Some(Access::Package),
        "private" => Some(Access::Private),
        _ => None,
    }
}
