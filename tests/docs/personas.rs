//! PERSONAS.md. The table under each persona's heading says who it builds on, which ways of running
//! docov it uses, and its areas: the paths whose changes reach it. The matrix and the areas table
//! near the top are written from those tables. This fails when either is stale, an area isn't a path
//! in the repository, a Builds on link isn't a persona, Uses names something other than [`USES`] or a
//! way the persona already inherits, a Words term isn't in the README or docs/, or an Ask of a change
//! bullet doesn't start `Blocks:` or `Note:`.
//!
//! `DOCOV_PERSONAS_PICK` set to a list of changed files, one per line as `gh pr diff --name-only`
//! prints them, makes `pick_prints_the_personas_a_change_reaches` print the personas whose areas
//! hold any of them (with `-- --nocapture`).

use std::{env, fs, path::Path};

use indexmap::IndexMap;

use crate::current;

/// The ways of running docov a Uses cell can name, in this order.
const USES: [&str; 5] = ["npm", "Cargo", "LSP", "Action", "pre-commit"];

/// What Builds on, Uses or Areas says when there's nothing to list, and Uses when a persona adds
/// nothing to what it builds on.
const EMPTY: [&str; 3] = ["(base)", "(none)", "(inherited only)"];

const HEADER: &str = "| Builds on | Uses | Areas |";

const WORDS: &str = "| They say | docov says |";

const ASK: &str = "**Ask of a change**";

/// What writes a block from the personas.
type Write = fn(&[Persona]) -> String;

/// Each block written from the tables: its name, which its two marker comments carry, and what
/// writes it.
const BLOCKS: [(&str, Write); 2] = [("matrix", matrix), ("areas", areas_table)];

/// A persona: its heading, the heading's anchor, the anchors it builds on, the ways of running docov
/// it lists (as places in [`USES`]), its areas, and the lines from its heading to the next heading of
/// its level or higher.
struct Persona<'a> {
    name: &'a str,
    anchor: String,
    builds_on: Vec<&'a str>,
    uses: Vec<usize>,
    areas: Vec<&'a str>,
    section: &'a [&'a str],
}

/// The marker comments a block goes between.
fn markers(block: &str) -> (String, String) {
    (
        format!(
            "<!-- {block}: written by tests/docs.rs from the tables below: run `DOCOV_BLESS=1 cargo test --test docs` -->"
        ),
        format!("<!-- end of {block} -->"),
    )
}

/// The anchor GitHub gives a heading.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// A table row's cells.
fn cells(row: &str) -> Vec<&str> {
    row.trim().trim_matches('|').split('|').map(str::trim).collect()
}

/// A cell's comma-separated parts, or none for an [`EMPTY`] one.
fn parts(cell: &str) -> Vec<&str> {
    if EMPTY.contains(&cell) { vec![] } else { cell.split(", ").collect() }
}

/// A link to a persona.
fn link(persona: &Persona) -> String {
    format!("[{}](#{})", persona.name, persona.anchor)
}

/// Each heading with a persona table right under it. A heading without one groups personas.
fn personas<'a>(lines: &'a [&'a str], problems: &mut Vec<String>) -> Vec<Persona<'a>> {
    let mut found = vec![];
    for (at, line) in lines.iter().enumerate() {
        let Some((hashes, name)) = line.split_once(' ').filter(|(hashes, _)| matches!(*hashes, "###" | "####")) else {
            continue;
        };
        if lines.get(at + 2) != Some(&HEADER) {
            continue;
        }
        let [builds_on, uses, areas] = cells(lines.get(at + 4).copied().unwrap_or_default())[..] else {
            problems.push(format!("{name}: its table needs a row with a cell for each of {HEADER}"));
            continue;
        };
        let end = lines[at + 1..]
            .iter()
            .position(|next| {
                next.split_once(' ').is_some_and(|(h, _)| h.chars().all(|c| c == '#') && h.len() <= hashes.len())
            })
            .map_or(lines.len(), |offset| at + 1 + offset);
        let mut builds_on: Vec<&str> = parts(builds_on);
        for link in &mut builds_on {
            match link.split_once("](#") {
                Some((_, rest)) if rest.ends_with(')') => *link = &rest[..rest.len() - 1],
                _ => problems.push(format!("{name}: Builds on \"{link}\" isn't (base) or a link to a persona")),
            }
        }
        let uses: Option<Vec<usize>> = parts(uses).iter().map(|used| USES.iter().position(|u| u == used)).collect();
        if !uses.as_ref().is_some_and(|at| at.is_sorted_by(|a, b| a < b)) {
            problems
                .push(format!("{name}: Uses lists {}, each once in that order, or (inherited only)", USES.join(", ")));
        }
        found.push(Persona {
            name,
            anchor: anchor(name),
            builds_on,
            uses: uses.unwrap_or_default(),
            areas: parts(areas),
            section: &lines[at..end],
        });
    }
    found
}

/// The personas `persona` builds on at any depth, each once. A link to no persona leads nowhere, and
/// the check reports it.
fn ancestors<'a, 'b>(persona: &Persona, personas: &'b [Persona<'a>]) -> Vec<&'b Persona<'a>> {
    let mut found: Vec<&Persona> = vec![];
    let mut queue = persona.builds_on.clone();
    while let Some(key) = queue.pop() {
        if let Some(parent) = personas.iter().find(|p| p.anchor == key && p.anchor != persona.anchor)
            && !found.iter().any(|f| f.anchor == key)
        {
            found.push(parent);
            queue.extend(&parent.builds_on);
        }
    }
    found
}

/// What's wrong with a persona's links, inherited ways of running docov, areas, Ask of a change and
/// Words, given `docs`, the README and docs/ in lowercase.
fn problems(root: &Path, persona: &Persona, personas: &[Persona], docs: &str) -> Vec<String> {
    let name = persona.name;
    let mut problems = vec![];
    for parent in persona.builds_on.iter().filter(|parent| !personas.iter().any(|p| p.anchor == **parent)) {
        problems.push(format!("{name}: builds on #{parent}, which isn't a persona"));
    }
    for base in ancestors(persona, personas) {
        for used in persona.uses.iter().filter(|used| base.uses.contains(used)) {
            problems.push(format!("{name}: {} comes from {}: take it out of Uses", USES[*used], base.name));
        }
    }
    for (index, area) in persona.areas.iter().enumerate() {
        if !root.join(area).exists() {
            problems.push(format!("{name}: area {area} isn't in the repository"));
        }
        if persona.areas[..index].contains(area) {
            problems.push(format!("{name}: lists area {area} twice"));
        }
    }
    let ask = persona.section.iter().position(|line| *line == ASK);
    let bullets: Vec<&str> = ask
        .map(|at| &persona.section[at + 1..])
        .unwrap_or_default()
        .iter()
        .take_while(|line| !line.starts_with("**") && !line.starts_with('#'))
        .filter_map(|line| line.strip_prefix("- "))
        .collect();
    if bullets.is_empty() {
        problems.push(format!("{name}: needs an {ASK} with at least one bullet"));
    }
    for bullet in bullets.iter().filter(|bullet| !bullet.starts_with("Blocks: ") && !bullet.starts_with("Note: ")) {
        problems.push(format!("{name}: \"{bullet}\" needs to start Blocks: or Note:"));
    }
    let words = persona.section.iter().position(|line| *line == WORDS);
    for row in words
        .and_then(|at| persona.section.get(at + 2..))
        .unwrap_or_default()
        .iter()
        .take_while(|row| row.starts_with('|'))
    {
        for term in cells(row)[1].split(", ") {
            if !docs.contains(&term.trim_matches('`').to_lowercase()) {
                problems.push(format!("{name}: \"{term}\" isn't a word the README or docs/ use"));
            }
        }
    }
    problems
}

/// Each persona, what it builds on, and each way of running docov it uses: `yes` when it lists it,
/// `inherited` when a persona it builds on does.
fn matrix(personas: &[Persona]) -> String {
    let rows: String = personas
        .iter()
        .map(|persona| {
            let from = ancestors(persona, personas);
            let builds_on: Vec<String> =
                personas.iter().filter(|p| persona.builds_on.contains(&p.anchor.as_str())).map(link).collect();
            let cells: Vec<&str> = (0..USES.len())
                .map(|used| match () {
                    () if persona.uses.contains(&used) => "yes",
                    () if from.iter().any(|base| base.uses.contains(&used)) => "inherited",
                    () => "",
                })
                .collect();
            let builds_on = if builds_on.is_empty() { "(base)".to_string() } else { builds_on.join(", ") };
            format!("| {} | {builds_on} | {} |\n", link(persona), cells.join(" | "))
        })
        .collect();
    format!(
        "\n\n| Persona | Builds on | {} |\n| --- | --- |{}\n{rows}\n",
        USES.join(" | "),
        " --- |".repeat(USES.len())
    )
}

/// Each area and the personas that list it, sorted by path.
fn areas_table(personas: &[Persona]) -> String {
    let mut areas: IndexMap<&str, Vec<String>> = IndexMap::new();
    for persona in personas {
        for area in &persona.areas {
            areas.entry(area).or_default().push(link(persona));
        }
    }
    areas.sort_unstable_keys();
    let rows: String =
        areas.iter().map(|(area, who)| format!("| [`{area}`]({area}) | {} |\n", who.join(", "))).collect();
    format!("\n\n| Area | Personas |\n| --- | --- |\n{rows}\n")
}

/// The personas with an area that holds any of `files`: a folder (ending in `/`) holds every file
/// under it, and a file only itself.
fn pick<'a>(personas: &'a [Persona], files: &[&str]) -> Vec<&'a str> {
    let holds = |area: &str, file: &str| if area.ends_with('/') { file.starts_with(area) } else { file == area };
    personas
        .iter()
        .filter(|persona| persona.areas.iter().any(|area| files.iter().any(|file| holds(area, file))))
        .map(|persona| persona.name)
        .collect()
}

/// PERSONAS.md's text, and the README and docs/ in lowercase.
fn read() -> (String, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut docs = fs::read_to_string(root.join("README.md")).unwrap();
    for page in fs::read_dir(root.join("docs")).unwrap() {
        docs += &fs::read_to_string(page.unwrap().path()).unwrap();
    }
    (fs::read_to_string(root.join("PERSONAS.md")).unwrap(), docs.to_lowercase())
}

#[test]
fn the_personas_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (markdown, docs) = read();
    let lines: Vec<&str> = markdown.lines().collect();
    let mut found = vec![];
    let personas = personas(&lines, &mut found);
    for persona in &personas {
        found.extend(problems(root, persona, &personas, &docs));
    }
    if personas.is_empty() {
        found.push("has no persona tables".into());
    }
    assert!(found.is_empty(), "PERSONAS.md:\n{}", found.join("\n"));
    let mut written = markdown.clone();
    for (block, write) in BLOCKS {
        let (start, end) = markers(block);
        let (Some(from), Some(to)) = (written.find(&start), written.find(&end)) else {
            panic!("PERSONAS.md needs {start} and {end} where the {block} goes");
        };
        written = format!("{}{}{}", &written[..from + start.len()], write(&personas), &written[to..]);
    }
    current("PERSONAS.md", &written);
}

#[test]
fn pick_finds_the_personas_whose_areas_hold_a_file() {
    let (markdown, _) = read();
    let lines: Vec<&str> = markdown.lines().collect();
    let personas = personas(&lines, &mut vec![]);
    assert_eq!(pick(&personas, &["src/lsp/convert.rs"]), ["Editor user"]);
    assert_eq!(
        pick(&personas, &["npm/docov/package.json", "action.yml"]),
        ["CLI user", "CI user", "Ecosystem package maintainer", "Node.js contributor"]
    );
    // A file area holds only that file, not one whose name starts the same.
    assert_eq!(pick(&personas, &["src/lsp.rs.bak", "PERSONAS.md"]), [] as [&str; 0]);
}

/// Prints the personas `DOCOV_PERSONAS_PICK`'s files reach, one per line. Without it, does nothing.
#[test]
fn pick_prints_the_personas_a_change_reaches() {
    let Some(files) = env::var_os("DOCOV_PERSONAS_PICK") else {
        return;
    };
    let files = files.to_string_lossy().into_owned();
    let (markdown, _) = read();
    let lines: Vec<&str> = markdown.lines().collect();
    let personas = personas(&lines, &mut vec![]);
    for name in pick(&personas, &files.lines().map(str::trim).collect::<Vec<_>>()) {
        println!("{name}");
    }
}
