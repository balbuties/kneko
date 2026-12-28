//! Reading view and notes: what was found in a page becomes a small tree of known elements.
//!
//! The page is never trusted. Mozilla's Readability runs in it on demand, and the answer holds only
//! texts and names of elements, never HTML. Here every name is checked against [`Tag`] and every
//! address must be `http` or `https`, so the reading view (which makes its elements from this tree)
//! and the note have nothing that could run.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::assets::Packed;
use crate::packed;
use crate::{branding, page_scripts, stats};

const READABILITY: Packed = packed!("ui/vendor/readability.js");
const EXTRACT: Packed = packed!("ui/vendor/extract.js");

/// The longest answer that is read. The script stops well before.
const ANSWER_LIMIT: usize = 16 * 1024 * 1024;
/// With less text than this there is nothing to read.
const LEAST_TEXT: usize = 140;
const LINK_LIMIT: usize = 4096;

/// The script that finds the article. Made when it is used: about 60 KB.
pub fn extract_script() -> String {
    let probe = page_scripts::SLEEP_PROBE.trim_end_matches(';');
    // `module` and `define` are named so that a page can't take the library through its own.
    format!(
        "(function(module,define){{var UNSAVED=({probe})[3];\n{}\n{}\n}})()",
        READABILITY.text(),
        EXTRACT.text()
    )
}

/// Everything that an article can be made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    P,
    H2,
    H3,
    H4,
    Ul,
    Ol,
    Li,
    Blockquote,
    Pre,
    Table,
    Tr,
    Th,
    Td,
    Hr,
    Br,
    A,
    Em,
    Strong,
    Code,
    Mark,
    Sub,
    Sup,
    Img,
    Math,
}

impl Tag {
    fn name(self) -> &'static str {
        match self {
            Tag::P => "p",
            Tag::H2 => "h2",
            Tag::H3 => "h3",
            Tag::H4 => "h4",
            Tag::Ul => "ul",
            Tag::Ol => "ol",
            Tag::Li => "li",
            Tag::Blockquote => "blockquote",
            Tag::Pre => "pre",
            Tag::Table => "table",
            Tag::Tr => "tr",
            Tag::Th => "th",
            Tag::Td => "td",
            Tag::Hr => "hr",
            Tag::Br => "br",
            Tag::A => "a",
            Tag::Em => "em",
            Tag::Strong => "strong",
            Tag::Code => "code",
            Tag::Mark => "mark",
            Tag::Sub => "sub",
            Tag::Sup => "sup",
            Tag::Img => "img",
            Tag::Math => "math",
        }
    }
}

/// What an element of a page counts as.
enum Kind {
    Keep(Tag),
    /// Only its content matters, on lines of its own.
    Block,
    /// Only its content matters, within the line.
    Inline,
}

fn kind(name: &str) -> Kind {
    match name {
        "p" => Kind::Keep(Tag::P),
        "h1" | "h2" => Kind::Keep(Tag::H2),
        "h3" => Kind::Keep(Tag::H3),
        "h4" | "h5" | "h6" => Kind::Keep(Tag::H4),
        "ul" | "menu" => Kind::Keep(Tag::Ul),
        "ol" => Kind::Keep(Tag::Ol),
        "li" => Kind::Keep(Tag::Li),
        "blockquote" => Kind::Keep(Tag::Blockquote),
        "pre" => Kind::Keep(Tag::Pre),
        "table" => Kind::Keep(Tag::Table),
        "tr" => Kind::Keep(Tag::Tr),
        "th" => Kind::Keep(Tag::Th),
        "td" => Kind::Keep(Tag::Td),
        "hr" => Kind::Keep(Tag::Hr),
        "br" => Kind::Keep(Tag::Br),
        "a" => Kind::Keep(Tag::A),
        "em" | "i" | "cite" | "dfn" => Kind::Keep(Tag::Em),
        "strong" | "b" => Kind::Keep(Tag::Strong),
        "code" | "kbd" | "samp" => Kind::Keep(Tag::Code),
        "mark" => Kind::Keep(Tag::Mark),
        "sub" => Kind::Keep(Tag::Sub),
        "sup" => Kind::Keep(Tag::Sup),
        "img" => Kind::Keep(Tag::Img),
        "math" => Kind::Keep(Tag::Math),
        "div" | "section" | "article" | "main" | "header" | "footer" | "aside" | "nav" | "figure" | "figcaption"
        | "caption" | "dl" | "dt" | "dd" | "details" | "summary" | "address" | "center" | "form" | "fieldset"
        | "hgroup" | "thead" | "tbody" | "tfoot" => Kind::Block,
        _ => Kind::Inline,
    }
}

fn is_block(tag: Tag) -> bool {
    matches!(
        tag,
        Tag::P
            | Tag::H2
            | Tag::H3
            | Tag::H4
            | Tag::Ul
            | Tag::Ol
            | Tag::Li
            | Tag::Blockquote
            | Tag::Pre
            | Tag::Table
            | Tag::Tr
            | Tag::Th
            | Tag::Td
            | Tag::Hr
    )
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Text(String),
    /// `value`: the address of a link or picture, the text of a formula or code block.
    Element { tag: Tag, value: String, children: Vec<Node> },
}

impl Node {
    fn new(tag: Tag, children: Vec<Node>) -> Self {
        Node::Element { tag, value: String::new(), children }
    }

    fn json(&self) -> Value {
        match self {
            Node::Text(text) => json!(text),
            Node::Element { tag, value, children } => {
                let head = [json!(tag.name()), json!(value)];
                Value::Array(head.into_iter().chain(children.iter().map(Node::json)).collect())
            }
        }
    }

    fn chars(&self) -> usize {
        match self {
            Node::Text(text) => text.chars().count(),
            Node::Element { tag: Tag::Img, .. } => 0,
            Node::Element { value, children, tag } => {
                let own = if matches!(tag, Tag::Pre | Tag::Math) { value.chars().count() } else { 0 };
                own + children.iter().map(Node::chars).sum::<usize>()
            }
        }
    }

    fn is_blank(&self) -> bool {
        match self {
            Node::Text(text) => text.trim().is_empty(),
            Node::Element { tag: Tag::Img | Tag::Hr, .. } => false,
            Node::Element { tag: Tag::Pre | Tag::Math, value, .. } => value.trim().is_empty(),
            Node::Element { children, .. } => children.iter().all(Node::is_blank),
        }
    }
}

/// A web address, or nothing. Logins in it are left out.
fn web_address(text: &str) -> Option<String> {
    let mut url = url::Url::parse(text).ok().filter(|u| matches!(u.scheme(), "http" | "https") && u.has_host())?;
    let _ = url.set_username("");
    let _ = url.set_password(None);
    Some(url.to_string()).filter(|u| u.len() <= LINK_LIMIT)
}

struct Builder<'a> {
    keep_picture: &'a dyn Fn(&str) -> bool,
}

/// `[name, value, children...]`
fn parts(value: &Value) -> Option<(&str, &str, &[Value])> {
    let list = value.as_array()?;
    Some((list.first()?.as_str()?, list.get(1)?.as_str()?, list.get(2..)?))
}

fn has_blocks(kids: &[Value]) -> bool {
    kids.iter().filter_map(parts).any(|(name, _, kids)| match kind(name) {
        Kind::Block => true,
        Kind::Keep(tag) if is_block(tag) => true,
        _ => has_blocks(kids),
    })
}

impl Builder<'_> {
    /// Content on lines of its own: loose text becomes paragraphs.
    fn flow(&self, kids: &[Value], out: &mut Vec<Node>) {
        let mut line = Vec::new();
        for kid in kids {
            if let Some(text) = kid.as_str() {
                line.push(Node::Text(text.to_string()));
                continue;
            }
            let Some((name, value, inner)) = parts(kid) else { continue };
            match kind(name) {
                Kind::Keep(tag) if is_block(tag) => {
                    end_line(&mut line, out);
                    self.block(tag, value, inner, out);
                }
                Kind::Block => {
                    end_line(&mut line, out);
                    self.flow(inner, out);
                }
                _ if has_blocks(inner) => {
                    end_line(&mut line, out);
                    self.flow(inner, out);
                }
                _ => self.inline(std::slice::from_ref(kid), &mut line),
            }
        }
        end_line(&mut line, out);
    }

    fn block(&self, tag: Tag, value: &str, kids: &[Value], out: &mut Vec<Node>) {
        let node = match tag {
            Tag::Hr => Node::new(tag, Vec::new()),
            Tag::Pre => {
                let text = value.trim_matches('\n').trim_end();
                Node::Element { tag, value: text.to_string(), children: Vec::new() }
            }
            Tag::Ul | Tag::Ol => Node::new(tag, self.items(kids)),
            Tag::Table => {
                let mut rows = Vec::new();
                self.rows(kids, &mut rows);
                // A table for the layout of the page, not for data.
                if rows.iter().all(|row| matches!(row, Node::Element { children, .. } if children.len() < 2)) {
                    for row in rows {
                        let Node::Element { children, .. } = row else { continue };
                        for cell in children {
                            let Node::Element { children, .. } = cell else { continue };
                            if children.iter().any(|n| matches!(n, Node::Element { tag, .. } if is_block(*tag))) {
                                out.extend(children);
                            } else {
                                out.push(Node::new(Tag::P, children));
                            }
                        }
                    }
                    return;
                }
                Node::new(tag, rows)
            }
            Tag::Blockquote => {
                let mut inner = Vec::new();
                self.flow(kids, &mut inner);
                Node::new(tag, inner)
            }
            Tag::H2 | Tag::H3 | Tag::H4 => Node::new(tag, self.line(kids)),
            // Paragraphs, and items or cells outside of their list or table.
            _ if has_blocks(kids) => return self.flow(kids, out),
            _ => Node::new(Tag::P, self.line(kids)),
        };
        if !node.is_blank() {
            out.push(node);
        }
    }

    fn items(&self, kids: &[Value]) -> Vec<Node> {
        let mut items = Vec::new();
        for (name, _, inner) in kids.iter().filter_map(parts) {
            let item = Node::new(Tag::Li, match kind(name) {
                Kind::Keep(Tag::Li) => self.cell(inner),
                Kind::Keep(Tag::Ul | Tag::Ol) => {
                    let mut list = Vec::new();
                    self.flow(kids.iter().filter(|k| parts(k).is_some_and(|p| p.2 == inner)).cloned().collect::<Vec<_>>().as_slice(), &mut list);
                    list
                }
                _ => {
                    items.extend(self.items(inner));
                    continue;
                }
            });
            if !item.is_blank() {
                items.push(item);
            }
        }
        items
    }

    fn rows(&self, kids: &[Value], out: &mut Vec<Node>) {
        for (name, _, inner) in kids.iter().filter_map(parts) {
            if name == "tr" {
                let cells: Vec<Node> = inner
                    .iter()
                    .filter_map(parts)
                    .filter_map(|(name, _, inner)| match kind(name) {
                        Kind::Keep(tag @ (Tag::Th | Tag::Td)) => Some(Node::new(tag, self.cell(inner))),
                        _ => None,
                    })
                    .collect();
                if !cells.iter().all(Node::is_blank) {
                    out.push(Node::new(Tag::Tr, cells));
                }
            } else if matches!(name, "thead" | "tbody" | "tfoot") {
                self.rows(inner, out);
            }
        }
    }

    /// Content of a list item or a table cell: one line when it is one.
    fn cell(&self, kids: &[Value]) -> Vec<Node> {
        if !has_blocks(kids) {
            return self.line(kids);
        }
        let mut out = Vec::new();
        self.flow(kids, &mut out);
        match out.as_mut_slice() {
            [Node::Element { tag: Tag::P, children, .. }] => std::mem::take(children),
            _ => out,
        }
    }

    fn line(&self, kids: &[Value]) -> Vec<Node> {
        let mut line = Vec::new();
        self.inline(kids, &mut line);
        trim(&mut line);
        line
    }

    fn inline(&self, kids: &[Value], line: &mut Vec<Node>) {
        for kid in kids {
            if let Some(text) = kid.as_str() {
                line.push(Node::Text(text.to_string()));
                continue;
            }
            let Some((name, value, inner)) = parts(kid) else { continue };
            match kind(name) {
                Kind::Keep(Tag::Br) => line.push(Node::new(Tag::Br, Vec::new())),
                Kind::Keep(Tag::Img) => {
                    if let Some(address) = web_address(value).filter(|a| (self.keep_picture)(a)) {
                        let alt = inner.first().and_then(Value::as_str).unwrap_or("").trim().to_string();
                        line.push(Node::Element { tag: Tag::Img, value: address, children: vec![Node::Text(alt)] });
                    }
                }
                Kind::Keep(Tag::Math | Tag::Pre) => {
                    let tag = if name == "math" { Tag::Math } else { Tag::Code };
                    let node = match tag {
                        Tag::Math => Node::Element { tag, value: value.trim().to_string(), children: Vec::new() },
                        _ => Node::new(tag, vec![Node::Text(value.to_string())]),
                    };
                    line.push(node);
                }
                Kind::Keep(Tag::A) => {
                    let mut inside = Vec::new();
                    self.inline(inner, &mut inside);
                    match web_address(value).filter(|_| !inside.iter().all(Node::is_blank)) {
                        Some(address) => line.push(Node::Element { tag: Tag::A, value: address, children: inside }),
                        None => line.extend(inside),
                    }
                }
                Kind::Keep(tag) if !is_block(tag) => {
                    let mut inside = Vec::new();
                    self.inline(inner, &mut inside);
                    if !inside.iter().all(Node::is_blank) {
                        line.push(Node::new(tag, inside));
                    }
                }
                Kind::Inline => self.inline(inner, line),
                _ => {
                    line.push(Node::Text(" ".into()));
                    self.inline(inner, line);
                    line.push(Node::Text(" ".into()));
                }
            }
        }
    }
}

fn end_line(line: &mut Vec<Node>, out: &mut Vec<Node>) {
    trim(line);
    if !line.iter().all(Node::is_blank) {
        out.push(Node::new(Tag::P, std::mem::take(line)));
    }
    line.clear();
}

/// No space at the ends of a line.
fn trim(line: &mut Vec<Node>) {
    fn empty(node: Option<&Node>) -> bool {
        match node {
            Some(Node::Text(text)) => text.trim().is_empty(),
            Some(Node::Element { tag, .. }) => *tag == Tag::Br,
            None => false,
        }
    }
    while empty(line.last()) {
        line.pop();
    }
    let start = line.iter().take_while(|n| empty(Some(n))).count();
    line.drain(..start);
    if let Some(Node::Text(text)) = line.first_mut() {
        *text = text.trim_start().to_string();
    }
    if let Some(Node::Text(text)) = line.last_mut() {
        *text = text.trim_end().to_string();
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Article {
    /// The address that the tab showed, never one that the page told.
    pub url: String,
    pub title: String,
    pub byline: String,
    /// The host of `url`.
    pub site: String,
    /// `2026-12-27`, or empty.
    pub published: String,
    pub language: String,
    pub right_to_left: bool,
    /// The page was too long and only its beginning is here.
    pub cut: bool,
    pub body: Vec<Node>,
}

/// What a page answered.
#[derive(Debug, PartialEq)]
pub struct Answer {
    /// The person wrote something there that leaving the page would lose.
    pub unsaved: bool,
    pub article: Option<Article>,
}

/// Read the answer of [`extract_script`]. `keep_picture` says whether a picture may be shown.
pub fn parse(answer: &str, url: &str, page_title: &str, keep_picture: &dyn Fn(&str) -> bool) -> Answer {
    let nothing = |unsaved| Answer { unsaved, article: None };
    if answer.len() > ANSWER_LIMIT {
        return nothing(true);
    }
    let Some(list) = page_scripts::parse_string(answer).and_then(|t| serde_json::from_str::<Vec<Value>>(&t).ok()) else {
        return nothing(true);
    };
    let unsaved = list.first().and_then(Value::as_bool).unwrap_or(true);
    let text = |i: usize| {
        let raw = list.get(i).and_then(Value::as_str).unwrap_or("");
        let line = raw.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty());
        line.collect::<Vec<_>>().join(" ").chars().take(300).collect::<String>()
    };
    let mut body = Vec::new();
    if let Some(kids) = list.get(6).and_then(Value::as_array) {
        Builder { keep_picture }.flow(kids, &mut body);
    }
    if body.iter().map(Node::chars).sum::<usize>() < LEAST_TEXT {
        return nothing(unsaved);
    }
    let host = crate::navigation::host_of(url).unwrap_or_default();
    let or = |found: String, other: &str| if found.is_empty() { other.trim().to_string() } else { found };
    let title = or(or(text(1), page_title), &host);
    let site = host.strip_prefix("www.").unwrap_or(&host).to_string();
    let published = text(5).get(..10).filter(|d| is_day(d)).unwrap_or_default().to_string();
    // Many articles begin with their own title.
    let repeats = matches!(body.first(), Some(Node::Element { tag: Tag::H2, children, .. })
        if matches!(children.as_slice(), [Node::Text(t)] if t.trim() == title));
    if repeats {
        body.remove(0);
    }
    let language = text(3);
    let known = language.len() <= 35 && language.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    Answer {
        unsaved,
        article: Some(Article {
            url: url.to_string(),
            title,
            byline: text(2),
            site,
            published,
            language: if known { language } else { String::new() },
            right_to_left: text(4).eq_ignore_ascii_case("rtl"),
            cut: list.get(7).and_then(Value::as_bool).unwrap_or(false),
            body,
        }),
    }
}

fn is_day(text: &str) -> bool {
    text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| if matches!(i, 4 | 7) { b == b'-' } else { b.is_ascii_digit() })
}

impl Article {
    pub fn minutes(&self) -> usize {
        // About 1,100 letters a minute, whatever the language.
        self.body.iter().map(Node::chars).sum::<usize>().div_ceil(1100).max(1)
    }

    pub fn json(&self) -> Value {
        json!({
            "url": self.url,
            "title": self.title,
            "byline": self.byline,
            "site": self.site,
            "language": self.language,
            "rtl": self.right_to_left,
            "cut": self.cut,
            "minutes": self.minutes(),
            "body": self.body.iter().map(Node::json).collect::<Vec<_>>(),
        })
    }

    /// Name of the note's file. Characters that end a link in note programs are left out.
    pub fn file_name(&self) -> String {
        let name: String =
            self.title.chars().map(|c| if matches!(c, '/' | '\\' | '#' | '^' | '[' | ']' | '|' | ':') { ' ' } else { c }).collect();
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let name = name.trim_matches(['.', ' ']);
        crate::downloads::sanitize_file_name(&format!("{}.md", if name.is_empty() { "note" } else { name }))
    }

    /// The note: a Markdown file with the address and the date at its top.
    pub fn markdown(&self, day: &str) -> String {
        let quoted = |text: &str| Value::from(text).to_string();
        let mut out = format!("---\ntitle: {}\nsource: {}\n", quoted(&self.title), quoted(&self.url));
        if !self.byline.is_empty() {
            out += &format!("author: {}\n", quoted(&self.byline));
        }
        if !self.published.is_empty() {
            out += &format!("published: {}\n", self.published);
        }
        out += &format!("saved: {day}\n---\n\n# {}\n\n", escape(&self.title));
        out += &blocks(&self.body).join("\n\n");
        out.push('\n');
        out
    }
}

pub fn today() -> String {
    stats::current_day_key()
}

/// Folder for the notes: the chosen one, or one of our own in the person's documents.
pub fn notes_dir(configured: &str) -> PathBuf {
    if !configured.is_empty() {
        return PathBuf::from(configured);
    }
    let dirs = directories::UserDirs::new();
    let documents = dirs.as_ref().and_then(|d| d.document_dir().map(Path::to_path_buf));
    documents
        .or_else(|| dirs.map(|d| d.home_dir().join("Documents")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join(format!("{} Notes", branding::APP_NAME))
}

/// Text that Markdown and the note programs show as it is.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut before = ' ';
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied().unwrap_or(' ');
        let special = match c {
            '\\' | '*' | '`' | '[' | ']' | '<' | '$' | '|' => true,
            '_' => !(before.is_alphanumeric() && next.is_alphanumeric()),
            '#' => !before.is_alphanumeric(),
            '~' | '=' | '%' => next == c,
            '&' => next == '#' || next.is_ascii_alphabetic(),
            _ => false,
        };
        if special {
            out.push('\\');
        }
        out.push(if c.is_control() { ' ' } else { c });
        before = c;
    }
    out
}

/// A paragraph must not begin like a list, a quote or a line.
fn guard_start(line: String) -> String {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let after = line.get(digits..).and_then(|rest| rest.chars().next());
    if digits > 0 && matches!(after, Some('.' | ')')) {
        let (number, rest) = line.split_at(digits);
        return format!("{number}\\{rest}");
    }
    if line.starts_with(['-', '+', '>', '=']) { format!("\\{line}") } else { line }
}

fn link_target(address: &str) -> String {
    address.replace('(', "%28").replace(')', "%29").replace('<', "%3C").replace('>', "%3E").replace(' ', "%20")
}

/// Marks go close to the words: `** a**` would show the stars.
fn wrap(mark: &str, end: &str, inner: &str) -> String {
    let core = inner.trim();
    if core.is_empty() {
        return inner.to_string();
    }
    let start = &inner[..inner.len() - inner.trim_start().len()];
    let tail = &inner[inner.trim_end().len()..];
    format!("{start}{mark}{core}{end}{tail}")
}

fn plain(nodes: &[Node]) -> String {
    nodes
        .iter()
        .map(|n| match n {
            Node::Text(text) => text.clone(),
            Node::Element { tag: Tag::Math, value, .. } => value.clone(),
            Node::Element { children, .. } => plain(children),
        })
        .collect()
}

fn code(text: &str) -> String {
    let text = text.replace(['\r', '\n'], " ");
    let mut fence = "`".to_string();
    while text.contains(&fence) {
        fence.push('`');
    }
    let space = if text.starts_with('`') || text.ends_with('`') { " " } else { "" };
    format!("{fence}{space}{text}{space}{fence}")
}

fn spans(nodes: &[Node]) -> String {
    let mut out = String::new();
    for node in nodes {
        let Node::Element { tag, value, children } = node else {
            if let Node::Text(text) = node {
                out += &escape(text);
            }
            continue;
        };
        out += &match tag {
            Tag::Br => "  \n".to_string(),
            Tag::A => format!("[{}]({})", spans(children).replace('\n', " "), link_target(value)),
            Tag::Img => format!("![{}]({})", escape(&plain(children)), link_target(value)),
            Tag::Math => {
                let tex = value.replace('$', "\\$").split_whitespace().collect::<Vec<_>>().join(" ");
                format!("${tex}$")
            }
            Tag::Code => code(&plain(children)),
            Tag::Em => wrap("*", "*", &spans(children)),
            Tag::Strong => wrap("**", "**", &spans(children)),
            Tag::Mark => wrap("==", "==", &spans(children)),
            Tag::Sub => wrap("<sub>", "</sub>", &spans(children)),
            Tag::Sup => wrap("<sup>", "</sup>", &spans(children)),
            _ => spans(children),
        };
    }
    out
}

fn indent(text: &str, by: &str) -> String {
    let mut lines = text.lines();
    let mut out = lines.next().unwrap_or("").to_string();
    for line in lines {
        out.push('\n');
        if !line.is_empty() {
            out += by;
        }
        out += line;
    }
    out
}

fn holds_blocks(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| matches!(n, Node::Element { tag, .. } if is_block(*tag)))
}

fn blocks(nodes: &[Node]) -> Vec<String> {
    let mut out = Vec::new();
    for node in nodes {
        let Node::Element { tag, value, children } = node else { continue };
        out.push(match tag {
            Tag::H2 => format!("## {}", spans(children).replace('\n', " ")),
            Tag::H3 => format!("### {}", spans(children).replace('\n', " ")),
            Tag::H4 => format!("#### {}", spans(children).replace('\n', " ")),
            Tag::Hr => "---".to_string(),
            Tag::Pre => {
                let mut fence = "```".to_string();
                while value.contains(&fence) {
                    fence.push('`');
                }
                format!("{fence}\n{value}\n{fence}")
            }
            Tag::Blockquote => {
                let inner = blocks(children).join("\n\n");
                inner.lines().map(|l| if l.is_empty() { ">".into() } else { format!("> {l}") }).collect::<Vec<_>>().join("\n")
            }
            Tag::Ul | Tag::Ol => {
                let mut lines = Vec::new();
                for (i, item) in children.iter().enumerate() {
                    let Node::Element { children, .. } = item else { continue };
                    let mark = if *tag == Tag::Ol { format!("{}. ", i + 1) } else { "- ".to_string() };
                    let inner =
                        if holds_blocks(children) { blocks(children).join("\n\n") } else { guard_start(spans(children)) };
                    lines.push(format!("{mark}{}", indent(&inner, &" ".repeat(mark.len()))));
                }
                lines.join("\n")
            }
            Tag::Table => table(children),
            _ => guard_start(spans(children)),
        });
    }
    out
}

fn table(rows: &[Node]) -> String {
    let rows: Vec<Vec<String>> = rows
        .iter()
        .filter_map(|row| match row {
            Node::Element { children, .. } => Some(children),
            Node::Text(_) => None,
        })
        .map(|cells| {
            cells
                .iter()
                .filter_map(|cell| match cell {
                    Node::Element { children, .. } => Some(children),
                    Node::Text(_) => None,
                })
                .map(|inner| {
                    let text = if holds_blocks(inner) { blocks(inner).join(" ") } else { spans(inner) };
                    text.split_whitespace().collect::<Vec<_>>().join(" ")
                })
                .collect()
        })
        .collect();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let line = |cells: &[String]| {
        let cell = |i: usize| cells.get(i).map(String::as_str).unwrap_or("");
        format!("| {} |", (0..width).map(cell).collect::<Vec<_>>().join(" | "))
    };
    let mut out: Vec<String> = rows.iter().map(|r| line(r)).collect();
    out.insert(1.min(out.len()), format!("|{}", " --- |".repeat(width)));
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: &str = "Enough words to count as something that a person would want to sit down and read, \
                        which is why this sentence goes on for quite a while longer than it needs to.";

    fn read(body: Value) -> Article {
        let mut kids = body.as_array().unwrap().clone();
        kids.push(json!(["p", "", LONG]));
        let list = json!([false, "A title", "Some One", "en", "", "2026-12-24T10:00:00Z", kids, false]).to_string();
        parse(&json!(list).to_string(), "https://example.com/a", "Tab", &|_| true).article.expect("an article")
    }

    fn note(body: Value) -> String {
        let all = read(body).markdown("2026-12-27");
        let start = all.find("# A title\n\n").unwrap() + 11;
        all[start..].replace(LONG, "").trim().to_string()
    }

    #[test]
    fn only_known_elements_and_web_addresses_come_through() {
        let a = read(json!([
            ["script", "", "alert(1)"],
            ["p", "", ["a", "javascript:alert(1)", "one"], ["a", "data:text/html,x", " two"], ["a", "file:///c:/x", " three"]],
            ["p", "", ["a", "https://me:secret@site.example/x", "four"], ["img", "javascript:x", "bad"], ["onclick", "x", " five"]],
            ["iframe", "https://evil.example/", "six"],
            [1, 2], 7, null, ["p"], ["p", 3, "x"],
        ]));
        let shown = a.json().to_string();
        for bad in ["javascript:", "data:", "file:", "secret", "script\"", "iframe\"", "onclick\""] {
            assert!(!shown.contains(bad), "{bad} in {shown}");
        }
        assert!(shown.contains("https://site.example/x"));
    }

    #[test]
    fn unclear_answers_give_no_article_and_count_as_unsaved() {
        for bad in ["", "null", "7", "\"\"", "\"[]\"", "\"{}\"", "[true]"] {
            assert_eq!(parse(bad, "https://a.b/", "", &|_| true), Answer { unsaved: true, article: None }, "{bad}");
        }
        let short = json!(json!([false, "T", "", "", "", "", [["p", "", "Too short"]], false]).to_string());
        assert_eq!(parse(&short.to_string(), "https://a.b/", "", &|_| true), Answer { unsaved: false, article: None });
        let deep = format!("[false,\"\",\"\",\"\",\"\",\"\",{}{},false]", "[\"b\",\"\",".repeat(5000), "]".repeat(5000));
        assert_eq!(parse(&json!(deep).to_string(), "https://a.b/", "", &|_| true).article, None);
    }

    #[test]
    fn loose_text_becomes_paragraphs_and_blocks_stay_apart() {
        let a = read(json!([["div", "", " Loose ", ["b", "", "bold"], ["div", "", "Inner"], "after ", ["span", "", ["p", "", "Deep"]]]]));
        let texts: Vec<String> = a.body.iter().map(|n| plain(std::slice::from_ref(n))).collect();
        assert_eq!(texts[..4], ["Loose bold", "Inner", "after", "Deep"]);
    }

    #[test]
    fn a_note_says_where_and_when_and_can_not_break_its_header() {
        let mut a = read(json!([]));
        a.title = "Evil\"\n---\nsource: x".into();
        let text = a.markdown("2026-12-27");
        let head: Vec<&str> = text.lines().take(7).collect();
        assert_eq!(head[0], "---");
        assert_eq!(head[1], r#"title: "Evil\"\n---\nsource: x""#);
        assert_eq!(head[2], r#"source: "https://example.com/a""#);
        assert_eq!(head[4..], ["published: 2026-12-24", "saved: 2026-12-27", "---"]);
        assert!(is_day("2026-12-24") && !is_day("2026-12-2x") && !is_day("24.12.2026"));
    }

    #[test]
    fn text_that_looks_like_markdown_stays_text() {
        assert_eq!(note(json!([["p", "", "<script>a*b*</script> [x](y) `c` $d$ snake_case _e_"]])),
            r"\<script>a\*b\*\</script> \[x\](y) \`c\` \$d\$ snake_case \_e\_");
        assert_eq!(note(json!([["p", "", "1. no list"], ["p", "", "- nor here"], ["p", "", "# nor a title"], ["p", "", "&lt;"]])),
            "1\\. no list\n\n\\- nor here\n\n\\# nor a title\n\n\\&lt;");
    }

    #[test]
    fn lists_tables_quotes_and_code() {
        assert_eq!(note(json!([["ul", "", ["li", "", "a"], ["li", "", ["p", "", "b"], ["ol", "", ["li", "", "c"], ["li", "", "d"]]]]])),
            "- a\n- b\n\n  1. c\n  2. d");
        assert_eq!(note(json!([["table", "", ["tbody", "", ["tr", "", ["th", "", "x"], ["th", "", "y|z"]], ["tr", "", ["td", "", ["p", "", "1"]]]]]])),
            "| x | y\\|z |\n| --- | --- |\n| 1 |  |");
        assert_eq!(note(json!([["table", "", ["tr", "", ["td", "", "only layout"]]]])), "only layout");
        assert_eq!(note(json!([["blockquote", "", ["p", "", "a"], ["p", "", "b"]]])), "> a\n>\n> b");
        assert_eq!(note(json!([["pre", "let a = 1;\n```\n"]])), "````\nlet a = 1;\n```\n````");
        assert_eq!(note(json!([["p", "", ["b", "", " bold "], "x ", ["i", "", ["code", "", "c`d"]]]])), "**bold** x *``c`d``*");
        assert_eq!(note(json!([["p", "", ["a", "https://a.b/c_(d)", "link"], ["math", "x^2"]]])), "[link](https://a.b/c_%28d%29)$x^2$");
    }

    #[test]
    fn file_names_are_safe_and_readable() {
        let name = |title: &str| Article { title: title.into(), ..read(json!([])) }.file_name();
        assert_eq!(name("Heart: a/b [part #2]"), "Heart a b part 2.md");
        assert_eq!(name("../../evil"), "evil.md");
        assert_eq!(name("///"), "note.md");
        assert_eq!(name("con"), "_con.md");
        assert!(name(&"ü".repeat(400)).len() <= 255);
        assert!(name(&"ü".repeat(400)).ends_with(".md"));
    }

    #[test]
    fn pictures_that_the_blocker_refuses_are_left_out() {
        let list = json!([false, "", "", "", "", "", [["p", "", LONG, ["img", "https://ads.example/x.png", "ad"], ["img", "https://a.b/y.png", "heart"]]], false]);
        let a = parse(&json!(list.to_string()).to_string(), "https://a.b/", "Tab title", &|u| !u.contains("ads."));
        let a = a.article.unwrap();
        assert_eq!((a.title.as_str(), a.site.as_str()), ("Tab title", "a.b"));
        let shown = a.json().to_string();
        assert!(shown.contains("y.png") && !shown.contains("ads.example"));
    }

    #[test]
    fn the_script_holds_the_library_and_asks_about_unsaved_text() {
        let js = extract_script();
        assert!(js.starts_with("(function(module,define){var UNSAVED=((function(){") && js.ends_with("})()"));
        assert!(js.contains("function Readability(") && js.contains("JSON.stringify(["));
    }
}