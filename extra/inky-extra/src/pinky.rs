//! Port of lorenzo/pinky: the Inky templating language to HTML.
//!
//! pinky loads the template with `DOMDocument::loadHTML()` (after
//! `mb_encode_numericentity()`) and runs two XSL stylesheets over it with
//! libxslt: `inky-center.xsl` (the children of `<center>`), then
//! `inky.xsl` (the components). Each stylesheet's templates are Rust
//! functions here, over the tree of [`crate::html`]; XSLT's processing
//! model is kept where the output depends on it: templates see the
//! position of a node among the nodes `xsl:apply-templates` selected
//! (attributes before children for `node()|@*`), `xsl:attribute` and
//! `xsl:copy` of an attribute replace an attribute of the same name in
//! place, and `inky.xsl`'s `xsl:strip-space elements="*"` drops the
//! blank text nodes of its input first.
//!
//! Upstream: lorenzo/pinky src/pinky.php src/inky.xsl src/inky-center.xsl

use std::mem;

use php_dom_html::{self as html, Attribute, Document, Kind, NodeId};

/// `DOMDocument::loadHTML()`'s `ValueError` for an empty string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptySource;

impl EmptySource {
    /// The `ValueError` message.
    pub const MESSAGE: &'static str =
        "DOMDocument::loadHTML(): Argument #1 ($source) must not be empty";
}

/// `Pinky\transformString($xml)`: the transformed document.
///
/// # Errors
///
/// [`EmptySource`] for an empty string, as `loadHTML()` throws.
pub fn transform_string(xml: &[u8]) -> Result<Document, EmptySource> {
    Ok(transform_dom(&load_template_string(xml)?))
}

/// `Pinky\loadTemplateString($html)`: `loadHTML()` of the string with
/// the characters above U+007F as character references.
///
/// # Errors
///
/// [`EmptySource`] for an empty string.
pub fn load_template_string(source: &[u8]) -> Result<Document, EmptySource> {
    // The encoded string is ASCII, which loadHTML() refuses only when it
    // is empty.
    html::load_html(&encode_numeric_entities(source)).map_err(|_| EmptySource)
}

/// `Pinky\transformDOM($doc)`: the centering stylesheet, then the
/// general one.
#[must_use]
pub fn transform_dom(doc: &Document) -> Document {
    let centered = Center::run(doc);
    General::run(&strip_space(centered))
}

/// `mb_encode_numericentity($html, [0x80, 0x10FFFF, 0, 0x1FFFFF], 'UTF-8')`:
/// every character above U+007F as `&#N;`; each invalid UTF-8 sequence
/// (a maximal subpart, as mbstring reads them) as `?`.
#[must_use]
pub fn encode_numeric_entities(source: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(source.len());
    for chunk in source.utf8_chunks() {
        for c in chunk.valid().chars() {
            if c.is_ascii() {
                out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
            } else {
                out.extend_from_slice(format!("&#{};", u32::from(c)).as_bytes());
            }
        }
        if !chunk.invalid().is_empty() {
            out.push(b'?');
        }
    }
    out
}

/// XPath's `normalize-space()`.
fn normalize_space(s: &str) -> String {
    s.split([' ', '\t', '\n', '\r'])
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// XPath's `number()` of a string: `NaN` unless it is a decimal number
/// between optional whitespace.
fn number(s: &str) -> f64 {
    let t = s.trim_matches([' ', '\t', '\n', '\r']);
    let digits = t.strip_prefix('-').unwrap_or(t);
    let valid = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && digits.bytes().filter(|&b| b == b'.').count() <= 1
        && digits != ".";
    if valid {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `xsl:strip-space elements="*"`: the blank text nodes of elements go.
fn strip_space(mut doc: Document) -> Document {
    for id in 0..doc.nodes.len() {
        if matches!(doc.kind(id), Kind::Element { .. }) {
            let children = mem::take(&mut doc.nodes[id].children);
            let kept = children
                .into_iter()
                .filter(|&c| match doc.kind(c) {
                    Kind::Text(t) | Kind::Cdata(t) => !t.bytes().all(html::is_blank),
                    _ => true,
                })
                .collect();
            doc.nodes[id].children = kept;
        }
    }
    doc
}

/// A node `xsl:apply-templates` selects: a node, or an element's
/// attribute.
#[derive(Debug, Clone, Copy)]
enum Item {
    Node(NodeId),
    Attribute(NodeId, usize),
}

/// The source document, and the result tree being built.
struct Run<'a> {
    src: &'a Document,
    out: Document,
}

impl Run<'_> {
    fn name(&self, id: NodeId) -> Option<&str> {
        self.src.name(id)
    }

    fn parent_named(&self, id: NodeId, name: &str) -> Option<NodeId> {
        self.src
            .parent(id)
            .filter(|&p| self.src.name(p) == Some(name))
    }

    /// `@name` as a string (`''` when there is none). The source is a
    /// loaded document, whose values the parser keeps as UTF-8.
    fn attr(&self, id: NodeId, name: &str) -> &str {
        self.src
            .attribute(id, name)
            .map_or("", |a| str::from_utf8(a.value()).unwrap_or_default())
    }

    fn has(&self, id: NodeId, name: &str) -> bool {
        self.src.attribute(id, name).is_some()
    }

    /// `node()|@*`: the attributes, then the children.
    fn attributes_and_children(&self, id: NodeId) -> Vec<Item> {
        (0..self.src.attributes(id).len())
            .map(|i| Item::Attribute(id, i))
            .chain(self.src.children(id).iter().map(|&c| Item::Node(c)))
            .collect()
    }

    /// `node()`: the children.
    fn children(&self, id: NodeId) -> Vec<Item> {
        self.src
            .children(id)
            .iter()
            .map(|&c| Item::Node(c))
            .collect()
    }

    /// A literal result element.
    fn element(&mut self, parent: NodeId, name: &str, attributes: &[(&str, &str)]) -> NodeId {
        let id = self.out.create(Kind::Element {
            name: name.to_owned(),
            attributes: Vec::new(),
        });
        self.out.append(parent, id);
        for &(name, value) in attributes {
            self.set(id, name, value);
        }
        id
    }

    /// `xsl:attribute`.
    fn set(&mut self, id: NodeId, name: &str, value: &str) {
        self.out.set_attribute(
            id,
            Attribute {
                name: name.to_owned(),
                value: Some(value.as_bytes().to_vec()),
            },
        );
    }

    /// `xsl:copy-of` of the source element's attributes `keep` accepts.
    fn copy_attributes(&mut self, from: NodeId, to: NodeId, keep: impl Fn(&str) -> bool) {
        for attribute in self.src.attributes(from) {
            if keep(&attribute.name) {
                self.out.set_attribute(to, attribute.clone());
            }
        }
    }

    /// `xsl:copy-of select="@name"`.
    fn copy_attribute(&mut self, from: NodeId, to: NodeId, name: &str) {
        self.copy_attributes(from, to, |n| n == name);
    }

    /// The identity template (`match="node()|@*"`) for a node.
    fn copy(&mut self, item: Item, out: NodeId, apply: &mut dyn FnMut(&mut Self, &[Item], NodeId)) {
        match item {
            Item::Attribute(element, i) => {
                let attribute = self.src.attributes(element)[i].clone();
                self.out.set_attribute(out, attribute);
            }
            Item::Node(id) => match self.src.kind(id) {
                Kind::Element { name, .. } => {
                    let copy = self.out.create(Kind::Element {
                        name: name.clone(),
                        attributes: Vec::new(),
                    });
                    self.out.append(out, copy);
                    let items = self.attributes_and_children(id);
                    apply(self, &items, copy);
                }
                Kind::Text(text) | Kind::Cdata(text) => {
                    let text = text.clone();
                    self.out.append_text(out, &text);
                }
                kind @ (Kind::Comment(_) | Kind::ProcessingInstruction { .. }) => {
                    let copy = self.out.create(kind.clone());
                    self.out.append(out, copy);
                }
                Kind::Document | Kind::DocumentType { .. } => {}
            },
        }
    }
}

/// `inky-center.xsl`.
struct Center<'a>(Run<'a>);

impl Center<'_> {
    fn run(doc: &Document) -> Document {
        let mut center = Center(Run {
            src: doc,
            out: Document::new(),
        });
        let items = center.0.children(0);
        center.apply(&items, 0);
        center.0.out
    }

    fn apply(&mut self, items: &[Item], out: NodeId) {
        for &item in items {
            self.template(item, out);
        }
    }

    fn template(&mut self, item: Item, out: NodeId) {
        let run = &mut self.0;
        if let Item::Node(id) = item
            && let Some(name) = run.name(id)
        {
            // <xsl:template match="center/menu/item">
            if name == "item"
                && let Some(menu) = run.parent_named(id, "menu")
                && run.parent_named(menu, "center").is_some()
            {
                let copy = run.element(out, "item", &[]);
                let class = format!("float-center {}", run.attr(id, "class"));
                run.set(copy, "class", &class);
                let items = run.attributes_and_children(id);
                self.apply(&items, copy);
                return;
            }
            // <xsl:template match="center/*">
            if run.parent_named(id, "center").is_some() {
                let name = name.to_owned();
                let copy = run.element(out, &name, &[]);
                run.set(copy, "align", "center");
                let class = normalize_space(&format!(" float-center {} ", run.attr(id, "class")));
                run.set(copy, "class", &class);
                let items = run.attributes_and_children(id);
                self.apply(&items, copy);
                return;
            }
        }
        // <xsl:template match="node()|@*">
        self.0.copy(item, out, &mut |run, items, out| {
            let mut center = Center(Run {
                src: run.src,
                out: mem::take(&mut run.out),
            });
            center.apply(items, out);
            run.out = center.0.out;
        });
    }
}

/// `inky.xsl`.
struct General<'a>(Run<'a>);

/// `$columnCount`.
const COLUMN_COUNT: f64 = 12.0;

impl General<'_> {
    fn run(doc: &Document) -> Document {
        let mut general = General(Run {
            src: doc,
            out: Document::new(),
        });
        let items = general.0.children(0);
        general.apply(&items, 0);
        general.0.out
    }

    /// `xsl:apply-templates`: each item with its position and the size.
    fn apply(&mut self, items: &[Item], out: NodeId) {
        let size = items.len();
        for (i, &item) in items.iter().enumerate() {
            self.template(item, i + 1, size, out);
        }
    }

    fn apply_children(&mut self, id: NodeId, out: NodeId) {
        let items = self.0.children(id);
        self.apply(&items, out);
    }

    fn template(&mut self, item: Item, position: usize, size: usize, out: NodeId) {
        if let Item::Node(id) = item
            && let Some(name) = self.0.name(id)
        {
            match name {
                "container" => return self.container(id, out),
                "row" => return self.row(id, out),
                "columns" => return self.columns(id, position, size, out),
                "spacer" => return self.spacer(id, out),
                "button" => return self.button(id, out),
                "menu" => return self.menu(id, out),
                "item" if self.0.parent_named(id, "menu").is_some() => return self.item(id, out),
                "callout" => return self.callout(id, out),
                "wrapper" => return self.wrapper(id, out),
                "block-grid" => return self.block_grid(id, out),
                "h-line" => return self.h_line(id, out),
                _ => {}
            }
        }
        self.0.copy(item, out, &mut |run, items, out| {
            let mut general = General(Run {
                src: run.src,
                out: mem::take(&mut run.out),
            });
            general.apply(items, out);
            run.out = general.0.out;
        });
    }

    /// `normalize-space(concat(@class, suffix))`.
    fn class_with(&self, id: NodeId, suffix: &str) -> String {
        normalize_space(&format!("{}{suffix}", self.0.attr(id, "class")))
    }

    /// `<xsl:template match="//container">`.
    fn container(&mut self, id: NodeId, out: NodeId) {
        let class = self.class_with(id, " container");
        let run = &mut self.0;
        let table = run.element(out, "table", &[("align", "center"), ("class", &class)]);
        run.copy_attributes(id, table, |n| n != "class");
        let tbody = run.element(table, "tbody", &[]);
        let tr = run.element(tbody, "tr", &[]);
        let td = run.element(tr, "td", &[]);
        self.apply_children(id, td);
    }

    /// `<xsl:template match="//row">`.
    fn row(&mut self, id: NodeId, out: NodeId) {
        let class = self.class_with(id, " row");
        let run = &mut self.0;
        let table = run.element(out, "table", &[("class", &class)]);
        run.copy_attributes(id, table, |n| n != "class");
        let tbody = run.element(table, "tbody", &[]);
        let tr = run.element(tbody, "tr", &[]);
        self.apply_children(id, tr);
    }

    /// `<xsl:template match="//columns">`.
    fn columns(&mut self, id: NodeId, position: usize, size: usize, out: NodeId) {
        let run = &self.0;
        let src = run.src;
        let siblings = src.parent(id).map_or(0, |p| {
            src.children(p)
                .iter()
                .filter(|&&c| matches!(src.kind(c), Kind::Element { .. }))
                .count()
        });
        let first = if position == 1 { "first" } else { "" };
        let last = if position == size { "last" } else { "" };
        let small = if run.has(id, "small") {
            run.attr(id, "small").to_owned()
        } else {
            "12".to_owned()
        };
        let large = if run.has(id, "large") {
            run.attr(id, "large").to_owned()
        } else if run.has(id, "small") {
            run.attr(id, "small").to_owned()
        } else {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a count of child elements, far below 2^52"
            )]
            let fraction = COLUMN_COUNT / siblings.max(1) as f64;
            format!("{}", fraction.floor())
        };
        let class = normalize_space(&format!(
            "small-{small} large-{large} {first} {last} columns {}",
            run.attr(id, "class")
        ));
        let has_row = src.children(id).iter().any(|&c| {
            src.name(c) == Some("row")
                || (matches!(src.kind(c), Kind::Element { .. })
                    && src
                        .attribute(c, "class")
                        .is_some_and(|a| a.value().windows(4).any(|w| w == b".row")))
        });
        let full = number(&large) == COLUMN_COUNT;
        let expander = !has_row
            && full
            && (!run.has(id, "no-expander") || run.attr(id, "no-expander") == "false");
        let run = &mut self.0;
        let th = run.element(out, "th", &[("class", &class)]);
        run.copy_attributes(id, th, |n| {
            !matches!(n, "class" | "large" | "small" | "no-expander")
        });
        let table = run.element(th, "table", &[]);
        let tr = run.element(table, "tr", &[]);
        let inner = run.element(tr, "th", &[]);
        self.apply_children(id, inner);
        if expander {
            self.0.element(tr, "th", &[("class", "expander")]);
        }
    }

    /// `<xsl:template match="//spacer">`.
    fn spacer(&mut self, id: NodeId, out: NodeId) {
        let run = &mut self.0;
        let show_or_hide = if run.has(id, "size-sm") {
            "hide-for-large"
        } else if run.has(id, "size-lg") {
            "show-for-large"
        } else {
            ""
        };
        let size = ["size-sm", "size-lg", "size"]
            .iter()
            .find(|&&n| run.has(id, n))
            .map_or_else(|| "16".to_owned(), |&n| run.attr(id, n).to_owned());
        let class = normalize_space(&format!("{} spacer {show_or_hide}", run.attr(id, "class")));
        Self::spacer_table(run, out, &class, &size);
        if run.has(id, "size-lg") && run.has(id, "size-sm") {
            let class =
                normalize_space(&format!("{} spacer show-for-large", run.attr(id, "class")));
            let size = run.attr(id, "size-lg").to_owned();
            Self::spacer_table(run, out, &class, &size);
        }
    }

    fn spacer_table(run: &mut Run<'_>, out: NodeId, class: &str, size: &str) {
        let table = run.element(out, "table", &[("class", class)]);
        let tbody = run.element(table, "tbody", &[]);
        let tr = run.element(tbody, "tr", &[]);
        let style = format!("font-size:{size}px;line-height:{size}px;");
        let td = run.element(tr, "td", &[("height", size), ("style", &style)]);
        run.out.append_text(td, "\u{a0}");
    }

    /// `<xsl:template match="//button">`.
    fn button(&mut self, id: NodeId, out: NodeId) {
        let class = self.class_with(id, " button");
        let expand = self.0.attr(id, "class").contains("expand");
        let run = &mut self.0;
        let table = run.element(out, "table", &[("class", &class)]);
        run.copy_attributes(id, table, |n| {
            !matches!(n, "class" | "href" | "data-href" | "target")
        });
        let tr = run.element(table, "tr", &[]);
        let td = run.element(tr, "td", &[]);
        let inner_table = run.element(td, "table", &[]);
        let inner_tr = run.element(inner_table, "tr", &[]);
        let cell = run.element(inner_tr, "td", &[]);
        let a = if expand {
            let center = run.element(cell, "center", &[]);
            run.element(
                center,
                "a",
                &[("align", "center"), ("class", "float-center")],
            )
        } else {
            run.element(cell, "a", &[])
        };
        run.copy_attribute(id, a, "target");
        run.copy_attribute(id, a, "href");
        if run.has(id, "data-href") {
            let href = run.attr(id, "data-href").to_owned();
            run.set(a, "href", &href);
        }
        self.apply_children(id, a);
        if expand {
            self.0.element(tr, "td", &[("class", "expander")]);
        }
    }

    /// `<xsl:template match="//menu">`.
    fn menu(&mut self, id: NodeId, out: NodeId) {
        let class = self.class_with(id, " menu");
        let run = &mut self.0;
        let table = run.element(out, "table", &[("class", &class)]);
        run.copy_attributes(id, table, |n| n != "class");
        let tr = run.element(table, "tr", &[]);
        let td = run.element(tr, "td", &[]);
        let inner_table = run.element(td, "table", &[]);
        let inner_tr = run.element(inner_table, "tr", &[]);
        self.apply_children(id, inner_tr);
    }

    /// `<xsl:template match="//menu/item">`.
    fn item(&mut self, id: NodeId, out: NodeId) {
        let class = self.class_with(id, " menu-item");
        let run = &mut self.0;
        let th = run.element(out, "th", &[("class", &class)]);
        let a = run.element(th, "a", &[]);
        run.copy_attribute(id, a, "target");
        run.copy_attribute(id, a, "href");
        self.apply_children(id, a);
    }

    /// `<xsl:template match="//callout">`.
    fn callout(&mut self, id: NodeId, out: NodeId) {
        let class = normalize_space(&format!("callout-inner {}", self.0.attr(id, "class")));
        let run = &mut self.0;
        let table = run.element(out, "table", &[("class", "callout")]);
        run.copy_attributes(id, table, |n| n != "class");
        let tr = run.element(table, "tr", &[]);
        let th = run.element(tr, "th", &[("class", &class)]);
        self.apply_children(id, th);
        self.0.element(tr, "th", &[("class", "expander")]);
    }

    /// `<xsl:template match="//wrapper">`.
    fn wrapper(&mut self, id: NodeId, out: NodeId) {
        let class = self.class_with(id, " wrapper");
        let run = &mut self.0;
        let table = run.element(out, "table", &[("class", &class), ("align", "center")]);
        run.copy_attributes(id, table, |n| n != "class");
        let tr = run.element(table, "tr", &[]);
        let td = run.element(tr, "td", &[("class", "wrapper-inner")]);
        self.apply_children(id, td);
    }

    /// `<xsl:template match="//block-grid">`.
    fn block_grid(&mut self, id: NodeId, out: NodeId) {
        let up = self.0.attr(id, "up").to_owned();
        let class = self.class_with(id, &format!(" block-grid up-{up}"));
        let run = &mut self.0;
        let table = run.element(out, "table", &[("class", &class)]);
        run.copy_attributes(id, table, |n| n != "class" && n != "up");
        let tr = run.element(table, "tr", &[]);
        self.apply_children(id, tr);
    }

    /// `<xsl:template match="//h-line">`.
    fn h_line(&mut self, id: NodeId, out: NodeId) {
        let class = self.class_with(id, " h-line");
        let run = &mut self.0;
        let table = run.element(out, "table", &[("class", &class)]);
        run.copy_attributes(id, table, |n| n != "class");
        let tr = run.element(table, "tr", &[]);
        let th = run.element(tr, "th", &[]);
        run.out.append_text(th, "\u{a0}");
    }
}
