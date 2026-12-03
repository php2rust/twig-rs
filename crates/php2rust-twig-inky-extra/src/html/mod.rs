//! `DOMDocument::loadHTML()` and `saveHTML()` as PHP 8.4 runs them on
//! libxml2 2.9.14.
//!
//! libxml's HTML 4 parser ([`parse`]) and serializer ([`serialize`]), and
//! the tree they build, for the documents lorenzo/pinky transforms.
//!
//! The rules follow libxml2 2.9.14's `HTMLparser.c`, `HTMLtree.c`,
//! `SAX2.c` and `entities.c` (MIT, LICENSE-libxml2), checked against what
//! PHP 8.4.27 produces (`tests/data/inky_extra.json`).
//!
//! Upstream: none

mod parser;
mod serializer;
pub mod tables;

pub use parser::parse;
pub use serializer::serialize;

/// A node id: the index in [`Document::nodes`]. The document is node 0.
pub type NodeId = usize;

/// An attribute: libxml keeps an attribute written without a value
/// (`<p hidden>`) as one with no children, which the serializer writes
/// as its name alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub value: Option<String>,
}

impl Attribute {
    /// The attribute's string value (`''` for one without a value).
    #[must_use]
    pub fn value(&self) -> &str {
        self.value.as_deref().unwrap_or_default()
    }
}

/// What a node is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Document,
    /// `<!DOCTYPE name PUBLIC "public" "system">`.
    DocumentType {
        name: Option<String>,
        public_id: Option<String>,
        system_id: Option<String>,
    },
    Element {
        name: String,
        attributes: Vec<Attribute>,
    },
    Text(String),
    /// The content of `<script>` and `<style>`, which libxml keeps as
    /// CDATA sections and writes as it is.
    Cdata(String),
    Comment(String),
    ProcessingInstruction {
        target: String,
        data: Option<String>,
    },
}

/// A node of the tree.
#[derive(Debug, Clone)]
pub struct Node {
    pub kind: Kind,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

/// An HTML document (libxml's `htmlDocPtr`).
#[derive(Debug, Clone)]
pub struct Document {
    pub nodes: Vec<Node>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// An empty document.
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: vec![Node {
                kind: Kind::Document,
                parent: None,
                children: Vec::new(),
            }],
        }
    }

    /// A new node, not yet in the tree.
    pub fn create(&mut self, kind: Kind) -> NodeId {
        self.nodes.push(Node {
            kind,
            parent: None,
            children: Vec::new(),
        });
        self.nodes.len() - 1
    }

    /// Appends `child` to `parent`'s children.
    pub fn append(&mut self, parent: NodeId, child: NodeId) {
        self.nodes[child].parent = Some(parent);
        self.nodes[parent].children.push(child);
    }

    /// Appends text to `parent`: to its last child when that is a text
    /// node, as libxml merges adjacent text.
    pub fn append_text(&mut self, parent: NodeId, text: &str) {
        if let Some(&last) = self.nodes[parent].children.last()
            && let Kind::Text(content) = &mut self.nodes[last].kind
        {
            content.push_str(text);
            return;
        }
        let node = self.create(Kind::Text(text.to_owned()));
        self.append(parent, node);
    }

    /// The node's kind.
    #[must_use]
    pub fn kind(&self, id: NodeId) -> &Kind {
        &self.nodes[id].kind
    }

    /// The node's children.
    #[must_use]
    pub fn children(&self, id: NodeId) -> &[NodeId] {
        &self.nodes[id].children
    }

    /// The node's parent.
    #[must_use]
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.nodes[id].parent
    }

    /// The element's name, or `None` for another node.
    #[must_use]
    pub fn name(&self, id: NodeId) -> Option<&str> {
        match &self.nodes[id].kind {
            Kind::Element { name, .. } => Some(name),
            _ => None,
        }
    }

    /// The element's attributes (none for another node).
    #[must_use]
    pub fn attributes(&self, id: NodeId) -> &[Attribute] {
        match &self.nodes[id].kind {
            Kind::Element { attributes, .. } => attributes,
            _ => &[],
        }
    }

    /// The element's attribute `name`.
    #[must_use]
    pub fn attribute(&self, id: NodeId, name: &str) -> Option<&Attribute> {
        self.attributes(id).iter().find(|a| a.name == name)
    }

    /// Sets the element's attribute: in place when it has one of that
    /// name (libxml's `xmlSetProp()`, which `xsl:attribute` and
    /// `xsl:copy` of an attribute use), else at the end.
    pub fn set_attribute(&mut self, id: NodeId, attribute: Attribute) {
        if let Kind::Element { attributes, .. } = &mut self.nodes[id].kind {
            if let Some(existing) = attributes.iter_mut().find(|a| a.name == attribute.name) {
                existing.value = attribute.value;
            } else {
                attributes.push(attribute);
            }
        }
    }
}

/// `IS_BLANK_CH`: space, tab, line feed, carriage return.
#[must_use]
pub const fn is_blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

/// `IS_CHAR`: the code points XML allows.
#[must_use]
pub const fn is_char(c: u32) -> bool {
    matches!(c, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x1_0000..=0x10_FFFF)
}

/// `htmlTagLookup()`: the HTML 4 element of that (lowercase) name.
#[must_use]
pub fn element(name: &str) -> Option<&'static tables::Element> {
    tables::ELEMENTS
        .binary_search_by(|e| e.name.cmp(name))
        .ok()
        .map(|i| &tables::ELEMENTS[i])
}

/// `htmlIsBooleanAttr()`: written without a value (case-insensitive).
#[must_use]
pub fn is_boolean_attribute(name: &str) -> bool {
    tables::BOOLEAN_ATTRIBUTES
        .iter()
        .any(|a| a.eq_ignore_ascii_case(name))
}
