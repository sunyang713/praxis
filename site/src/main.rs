mod flow;
mod seq;
mod vega;

use leptos::prelude::*;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::env;
use std::error::Error;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

const CSS: &str = concat!(
    include_str!("../../src/wui/tokens.css"),
    include_str!("../../src/wui/style.css")
);
const ARRANGEMENT: &str = include_str!("../../src/wui/arrangement.css");
const DOCS: &str = include_str!("docs.css");
const MARK: &str = include_str!("../../brand/mark.svg");
const MARK_DARK: &str = include_str!("../../brand/mark-dark.svg");
const FIRST: &str = "<h1>Praxis</h1><ul>\
    <li><a href=\"docs/\">The documentation</a></li>\
    <li><a href=\"stores/\">The example stores</a></li></ul>";

fn place(file: &str) -> Vec<String> {
    file.strip_suffix(".md")
        .unwrap_or(file)
        .split('/')
        .filter(|part| !part.is_empty() && *part != "README")
        .map(str::to_owned)
        .collect()
}

fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn escaped(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            c => c.to_string(),
        })
        .collect()
}

fn within(file: &str, link: &str) -> String {
    Path::new(file)
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join(link)
        .components()
        .fold(Vec::new(), |parts: Vec<String>, part| match part {
            Component::ParentDir => parts
                .iter()
                .take(parts.len().saturating_sub(1))
                .cloned()
                .collect(),
            Component::Normal(name) => [parts, vec![name.to_string_lossy().into_owned()]].concat(),
            Component::CurDir | Component::RootDir | Component::Prefix(_) => parts,
        })
        .join("/")
}

fn route(from: &str, to: &str) -> String {
    let path: String = std::iter::repeat_n("../".to_owned(), place(from).len())
        .chain(place(to).iter().map(|folder| format!("{folder}/")))
        .collect();
    if path.is_empty() {
        "./".to_owned()
    } else {
        path
    }
}

fn linked(files: &[String], source: &str, file: &str, link: &str) -> String {
    let (path, anchor) = link
        .split_once('#')
        .map_or((link, String::new()), |(path, anchor)| {
            (path, format!("#{anchor}"))
        });
    match (link.contains(':'), path.is_empty()) {
        (true, _) | (false, true) => link.to_owned(),
        (false, false) => {
            let target = within(file, path);
            if files.contains(&target) {
                format!("{}{anchor}", route(file, &target))
            } else {
                format!("{source}/{target}{anchor}")
            }
        }
    }
}

fn heading(events: &[Event], from: usize) -> String {
    events
        .iter()
        .skip(from)
        .take_while(|event| !matches!(event, Event::End(TagEnd::Heading(_))))
        .filter_map(|event| match event {
            Event::Text(text) | Event::Code(text) => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn sections(files: &[String], index: &str, text: &str) -> Vec<(String, Vec<String>)> {
    let events: Vec<Event> = Parser::new_ext(text, Options::ENABLE_TABLES).collect();
    events
        .iter()
        .enumerate()
        .fold(
            Vec::new(),
            |sections: Vec<(String, Vec<String>)>, (at, event)| match event {
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                }) => [sections, vec![(heading(&events, at + 1), Vec::new())]].concat(),
                Event::Start(Tag::Link { dest_url, .. }) => {
                    let target = within(index, dest_url.split('#').next().unwrap_or_default());
                    let listed = sections.iter().any(|(_, pages)| pages.contains(&target));
                    match sections.split_last() {
                        Some(((title, pages), before)) if files.contains(&target) && !listed => [
                            before.to_vec(),
                            vec![(title.clone(), [pages.clone(), vec![target]].concat())],
                        ]
                        .concat(),
                        _ => sections,
                    }
                }
                _ => sections,
            },
        )
        .into_iter()
        .filter(|(_, pages)| !pages.is_empty())
        .collect()
}

fn rendered(
    files: &[String],
    source: &str,
    file: &str,
    text: &str,
) -> Result<(String, String), String> {
    let events: Vec<Event> =
        Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH).collect();
    let cell = |at: usize| -> &'static str {
        events
            .iter()
            .take(at)
            .rev()
            .find_map(|event| match event {
                Event::Start(Tag::TableHead) => Some("th"),
                Event::End(TagEnd::TableHead) => Some("td"),
                _ => None,
            })
            .unwrap_or("td")
    };
    let title = events
        .iter()
        .position(|event| {
            matches!(
                event,
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H1,
                    ..
                })
            )
        })
        .map_or_else(|| file.to_owned(), |at| heading(&events, at + 1));
    let figures = events
        .iter()
        .enumerate()
        .filter_map(|(at, event)| match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(language)))
                if ["mermaid", "vega"].contains(&language.as_ref()) =>
            {
                let text: String = events
                    .iter()
                    .skip(at + 1)
                    .take_while(|event| !matches!(event, Event::End(TagEnd::CodeBlock)))
                    .filter_map(|event| match event {
                        Event::Text(text) => Some(text.as_ref()),
                        _ => None,
                    })
                    .collect();
                Some(
                    match (
                        language.as_ref(),
                        text.trim_start().starts_with("sequenceDiagram"),
                    ) {
                        ("vega", _) => vega::drawn(&text),
                        (_, true) => seq::drawn(&text),
                        (_, false) => flow::drawn(&text),
                    }
                    .map(|figure| (at, figure))
                    .map_err(|e| format!("{file}: a {language} block: {e}")),
                )
            }
            _ => None,
        })
        .collect::<Result<std::collections::BTreeMap<usize, String>, String>>();
    let figure = |at: usize| -> Option<&String> {
        events
            .iter()
            .take(at + 1)
            .enumerate()
            .rev()
            .find_map(|(start, event)| match event {
                Event::Start(Tag::CodeBlock(_)) => Some(start),
                Event::End(TagEnd::CodeBlock) if start < at => Some(usize::MAX),
                _ => None,
            })
            .and_then(|start| figures.as_ref().ok().and_then(|drawn| drawn.get(&start)))
    };
    let body = events
        .iter()
        .enumerate()
        .map(|(at, event)| match event {
            Event::Start(Tag::CodeBlock(_)) if figure(at).is_some() => {
                figure(at).cloned().unwrap_or_default()
            }
            Event::Text(_) | Event::End(TagEnd::CodeBlock) if figure(at).is_some() => String::new(),
            Event::Start(tag) => match tag {
                Tag::Paragraph => "<p>".to_owned(),
                Tag::Heading { level, .. } => {
                    format!("<{level} id=\"{}\">", escaped(&slug(&heading(&events, at + 1))))
                }
                Tag::BlockQuote(_) => "<blockquote>".to_owned(),
                Tag::CodeBlock(CodeBlockKind::Fenced(language)) if !language.is_empty() => {
                    format!("<pre><code class=\"language-{}\">", escaped(language))
                }
                Tag::CodeBlock(_) => "<pre><code>".to_owned(),
                Tag::List(None) => "<ul>".to_owned(),
                Tag::List(Some(1)) => "<ol>".to_owned(),
                Tag::List(Some(first)) => format!("<ol start=\"{first}\">"),
                Tag::Item => "<li>".to_owned(),
                Tag::Table(_) => "<table>".to_owned(),
                Tag::TableHead => "<thead><tr>".to_owned(),
                Tag::TableRow => "<tr>".to_owned(),
                Tag::TableCell => format!("<{}>", cell(at)),
                Tag::Emphasis => "<em>".to_owned(),
                Tag::Strong => "<strong>".to_owned(),
                Tag::Strikethrough => "<del>".to_owned(),
                Tag::Link { dest_url, .. } => format!(
                    "<a href=\"{}\">",
                    escaped(&linked(files, source, file, dest_url))
                ),
                Tag::Image { dest_url, .. } => {
                    format!("<img src=\"{}\" alt=\"\">", escaped(dest_url))
                }
                _ => String::new(),
            },
            Event::End(end) => match end {
                TagEnd::Paragraph => "</p>\n".to_owned(),
                TagEnd::Heading(level) => format!("</{level}>\n"),
                TagEnd::BlockQuote(_) => "</blockquote>\n".to_owned(),
                TagEnd::CodeBlock => "</code></pre>\n".to_owned(),
                TagEnd::List(true) => "</ol>\n".to_owned(),
                TagEnd::List(false) => "</ul>\n".to_owned(),
                TagEnd::Item => "</li>\n".to_owned(),
                TagEnd::Table => "</tbody></table>\n".to_owned(),
                TagEnd::TableHead => "</tr></thead>\n<tbody>".to_owned(),
                TagEnd::TableRow => "</tr>\n".to_owned(),
                TagEnd::TableCell => format!("</{}>", cell(at)),
                TagEnd::Emphasis => "</em>".to_owned(),
                TagEnd::Strong => "</strong>".to_owned(),
                TagEnd::Strikethrough => "</del>".to_owned(),
                TagEnd::Link => "</a>".to_owned(),
                _ => String::new(),
            },
            Event::Text(text) => escaped(text),
            Event::Code(text) => format!("<code>{}</code>", escaped(text)),
            Event::Html(raw) | Event::InlineHtml(raw) => raw.to_string(),
            Event::SoftBreak => "\n".to_owned(),
            Event::HardBreak => "<br>\n".to_owned(),
            Event::Rule => "<hr>\n".to_owned(),
            _ => String::new(),
        })
        .collect();
    figures.map(|_| (title, body))
}

fn page(title: &str, up: &str, side: String, body: String) -> String {
    let home = if up.is_empty() {
        "./".to_owned()
    } else {
        up.to_owned()
    };
    let document = view! {
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{format!("{title} · Praxis")}</title>
                <link rel="icon" href=format!("{up}mark.svg")/>
                <style inner_html=CSS></style>
                <style inner_html=ARRANGEMENT></style>
                <style inner_html=DOCS></style>
            </head>
            <body class="doc">
                <header>
                    <a class="brand" href=home>
                        <span class="mark light" inner_html=MARK></span>
                        <span class="mark dark" inner_html=MARK_DARK></span>
                        "Praxis"
                    </a>
                    <nav class="tabs" aria-label="tabs">
                        <a href=format!("{up}docs/")>"docs"</a>
                        <a href=format!("{up}stores/")>"stores"</a>
                    </nav>
                </header>
                <main>
                    {(!side.is_empty())
                        .then(|| {
                            view! { <nav class="side" aria-label="documents" inner_html=side></nav> }
                        })}
                    <article inner_html=body></article>
                </main>
            </body>
        </html>
    };
    format!(
        "<!doctype html>\n{}",
        Owner::new().with(|| document.to_html())
    )
}

fn main() -> ExitCode {
    let ran = (|| -> Result<usize, Box<dyn Error>> {
        let args: Vec<String> = env::args().skip(1).collect();
        let [out, source, files @ ..] = args.as_slice() else {
            return Err("usage: site OUT_DIR SOURCE_URL FILE.md...".into());
        };
        let out = PathBuf::from(out);
        let read = files
            .iter()
            .map(
                |file| -> Result<(&String, String, String), Box<dyn Error>> {
                    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                    let (title, body) = rendered(files, source, file, &text)?;
                    Ok((file, title, body))
                },
            )
            .collect::<Result<Vec<_>, _>>()?;
        let outline = files
            .first()
            .map(|index| {
                std::fs::read_to_string(index).map(|text| sections(files, index, &text))
            })
            .transpose()?
            .unwrap_or_default();
        read.iter().enumerate().try_for_each(
            |(at, (file, title, body))| -> Result<(), Box<dyn Error>> {
                let turn = |rel: &str, found: Option<&(&String, String, String)>| {
                    found.map_or_else(String::new, |(to, title, _)| {
                        format!(
                            "<a rel=\"{rel}\" href=\"{}\">{}</a>",
                            escaped(&route(file, to)),
                            escaped(title)
                        )
                    })
                };
                let link = |to: &String| -> String {
                    read.iter()
                        .find(|(from, _, _)| *from == to)
                        .map_or_else(String::new, |(_, title, _)| {
                            format!(
                                "<a{} href=\"{}\">{}</a>",
                                if to == *file { " class=\"on\"" } else { "" },
                                escaped(&route(file, to)),
                                escaped(title)
                            )
                        })
                };
                let side: String = files
                    .iter()
                    .take(1)
                    .map(link)
                    .chain(outline.iter().map(|(title, pages)| {
                        format!(
                            "<p class=\"part\">{}</p>{}",
                            escaped(title),
                            pages.iter().map(link).collect::<String>()
                        )
                    }))
                    .chain(
                        files
                            .iter()
                            .skip(1)
                            .filter(|to| !outline.iter().any(|(_, pages)| pages.contains(to)))
                            .map(link),
                    )
                    .collect();
                let folders = place(file);
                let into = folders
                    .iter()
                    .fold(out.clone(), |into, folder| into.join(folder));
                std::fs::create_dir_all(&into)?;
                Ok(std::fs::write(
                    into.join("index.html"),
                    page(
                        title,
                        &"../".repeat(folders.len()),
                        side,
                        format!(
                            "{body}<nav class=\"turn\" aria-label=\"previous and next\">{}{}</nav>",
                            turn(
                                "prev",
                                at.checked_sub(1).and_then(|before| read.get(before))
                            ),
                            turn("next", read.get(at + 1))
                        ),
                    ),
                )?)
            },
        )?;
        std::fs::write(out.join("mark.svg"), MARK)?;
        std::fs::write(
            out.join("index.html"),
            page("Praxis", "", String::new(), FIRST.to_owned()),
        )?;
        Ok(files.len())
    })();
    ran.map_or_else(
        |e| {
            eprintln!("site: {e}");
            ExitCode::FAILURE
        },
        |pages| {
            println!("site: {pages} pages");
            ExitCode::SUCCESS
        },
    )
}
