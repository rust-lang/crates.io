//! HTML sanitizer for rendered READMEs, built on [`pdfc_sanitize`].
//!
//! The input is parsed once with [`pdfc_sanitize::parse_fragment`] (an
//! allocation-light arena HTML5 parser) and then walked a single time, without
//! mutating the DOM: every node is either kept, unwrapped (its tags are
//! dropped but its children are kept) or dropped together with its subtree,
//! and kept nodes are serialized straight into the output string.
//!
//! The policy reproduces, byte for byte, the output of the `ammonia` 4.2.7
//! configuration `crates_io_markdown` used before:
//!
//! * `ammonia::Builder::default()` tags, attributes and URL schemes, plus the
//!   tags `input`, `picture`, `section` and `source`, plus the extra tag
//!   attributes listed in [`is_allowed_attribute`];
//! * `script` and `style` are removed together with their content, comments
//!   are stripped, every other disallowed element is unwrapped;
//! * an element that changes namespace where the parser could not have
//!   switched (everything inside `<svg>` and `<math>`), or an HTML element
//!   whose name belongs to SVG or `MathML`, is removed with its content;
//! * `class` is filtered against per-tag allow-lists, `id` values get the
//!   `user-content-` prefix, `<a>` gets `rel="nofollow noopener noreferrer"`;
//! * relative URLs (including every `srcset` candidate) are rewritten with
//!   [`SanitizeUrl::evaluate`] and dropped when it returns `None`;
//! * serialization follows `html5ever` 0.40 (the serializer `ammonia` used),
//!   including attribute order after `ammonia`'s `swap_remove` of dropped
//!   relative URLs.

mod srcset;

use crate::SanitizeUrl;
use htmlescape::encode_minimal;
use pdfc_sanitize::dom::{AttrNamespace, Attribute, Element, Namespace, NodeId, NodeKind};
use pdfc_sanitize::{Dom, Limits, Name};
use std::borrow::Cow;
use std::fmt::Write as _;
use url::Url;

/// Largest HTML document the sanitizer parses, in bytes.
const MAX_INPUT_BYTES: usize = 64 << 20;
/// Most DOM nodes a single parse may create.
const MAX_NODES: usize = 1 << 22;
/// Deepest nesting of open elements; deeper elements become siblings.
const MAX_NESTING_DEPTH: usize = 512;
/// Most attributes accepted on a single tag.
const MAX_ATTRIBUTES_PER_ELEMENT: usize = 1024;

/// Resource limits for parsing untrusted README HTML.
const LIMITS: Limits = Limits {
    input_bytes_max: MAX_INPUT_BYTES,
    nodes_max: MAX_NODES,
    depth_max: MAX_NESTING_DEPTH,
    attributes_per_element_max: MAX_ATTRIBUTES_PER_ELEMENT,
};

/// Value of the `rel` attribute forced onto every `<a>` element.
const LINK_REL: &str = "nofollow noopener noreferrer";

/// Prefix added to every `id` attribute value, to avoid DOM clobbering.
const ID_PREFIX: &str = "user-content-";

/// URL schemes allowed in absolute URLs (the `ammonia` defaults).
const ALLOWED_URL_SCHEMES: [&str; 25] = [
    "bitcoin",
    "ftp",
    "ftps",
    "geo",
    "http",
    "https",
    "im",
    "irc",
    "ircs",
    "magnet",
    "mailto",
    "mms",
    "mx",
    "news",
    "nntp",
    "openpgp4fpr",
    "sip",
    "sms",
    "smsto",
    "ssh",
    "tel",
    "url",
    "webcal",
    "wtai",
    "xmpp",
];

/// Classes allowed on `<code>` elements (syntax highlighting languages).
const CODE_CLASSES: [&str; 19] = [
    // Languages
    "language-bash",
    "language-c",
    "language-glsl",
    "language-go",
    "language-ini",
    "language-javascript",
    "language-json",
    "language-xml",
    "language-mermaid",
    "language-protobuf",
    "language-ruby",
    "language-rust",
    "language-scss",
    "language-sql",
    "language-toml",
    "language-yaml",
    // Aliases
    "language-rs",
    "language-clike",
    "language-markup",
];

/// Classes allowed on `<section>` elements.
const SECTION_CLASSES: [&str; 1] = ["footnotes"];

/// Classes allowed on `<div>` elements (GitHub-style alerts).
const DIV_CLASSES: [&str; 6] = [
    "markdown-alert",
    "markdown-alert-note",
    "markdown-alert-tip",
    "markdown-alert-important",
    "markdown-alert-warning",
    "markdown-alert-caution",
];

/// Classes allowed on `<p>` elements.
const P_CLASSES: [&str; 1] = ["markdown-alert-title"];

/// Element names that `ammonia` treats as SVG or `MathML`, so an HTML element
/// with one of these names is removed with its content (its
/// `check_expected_namespace` and `is_html_tag` rules). Sorted bytewise for
/// binary search; `a`, `font`, `script`, `span`, `style` and `title` are
/// excluded because they are valid HTML elements too.
#[rustfmt::skip]
const FOREIGN_ELEMENT_NAMES: [&str; 252] = [
    "abs", "and", "animate", "animateColor", "animateMotion", "animateTransform", "annotation",
    "annotation-xml", "apply", "approx", "arccos", "arccosh", "arccot", "arccoth", "arccsc",
    "arccsch", "arcsec", "arcsech", "arcsin", "arcsinh", "arctan", "arctanh", "arg", "bind",
    "bvar", "card", "cartesianproduct", "cbytes", "ceiling", "cerror", "ci", "circle", "clipPath",
    "cn", "codomain", "complexes", "compose", "condition", "conjugate", "cos", "cosh", "cot",
    "coth", "cs", "csc", "csch", "csymbol", "curl", "declare", "defs", "degree", "desc",
    "determinant", "diff", "discard", "divergence", "divide", "domain", "domainofapplication",
    "ellipse", "emptyset", "eq", "equivalent", "eulergamma", "exists", "exp", "exponentiale",
    "factorial", "factorof", "false", "feBlend", "feColorMatrix", "feComponentTransfer",
    "feComposite", "feConvolveMatrix", "feDiffuseLighting", "feDisplacementMap", "feDistantLight",
    "feDropShadow", "feFlood", "feFuncA", "feFuncB", "feFuncG", "feFuncR", "feGaussianBlur",
    "feImage", "feMerge", "feMergeNode", "feMorphology", "feOffset", "fePointLight",
    "feSpecularLighting", "feSpotLight", "feTile", "feTurbulence", "filter", "floor", "fn",
    "forall", "foreignObject", "g", "gcd", "geq", "grad", "gt", "ident", "image", "imaginary",
    "imaginaryi", "implies", "in", "infinity", "int", "integers", "intersect", "interval",
    "inverse", "lambda", "laplacian", "lcm", "leq", "limit", "line", "linearGradient", "list",
    "ln", "log", "logbase", "lowlimit", "lt", "maction", "maligngroup", "malignmark", "marker",
    "mask", "math", "matrix", "matrixrow", "max", "mean", "median", "menclose", "merror",
    "metadata", "mfenced", "mfrac", "mglyph", "mi", "min", "minus", "mlabeledtr", "mlongdiv",
    "mmultiscripts", "mn", "mo", "mode", "moment", "momentabout", "mover", "mpadded", "mpath",
    "mphantom", "mprescripts", "mroot", "mrow", "ms", "mscarries", "mscarry", "msgroup", "msline",
    "mspace", "msqrt", "msrow", "mstack", "mstyle", "msub", "msubsup", "msup", "mtable", "mtd",
    "mtext", "mtr", "munder", "munderover", "naturalnumbers", "neq", "none", "not", "notanumber",
    "notin", "notprsubset", "notsubset", "or", "otherwise", "outerproduct", "partialdiff", "path",
    "pattern", "pi", "piece", "piecewise", "plus", "polygon", "polyline", "power", "primes",
    "product", "prsubset", "quotient", "radialGradient", "rationals", "real", "reals", "rect",
    "reln", "rem", "root", "scalarproduct", "sdev", "sec", "sech", "selector", "semantics", "sep",
    "set", "setdiff", "share", "sin", "sinh", "stop", "subset", "sum", "svg", "switch", "symbol",
    "tan", "tanh", "tendsto", "text", "textPath", "times", "transpose", "true", "tspan", "union",
    "uplimit", "use", "variance", "vector", "vectorproduct", "view", "xor",
];

/// Sanitizes the HTML produced by `comrak` for a README.
///
/// Never panics on untrusted input. If the input exceeds one of the parser
/// [`LIMITS`], the whole document is returned HTML-escaped (as inert text).
pub(crate) fn sanitize_html(html: &str, sanitize_url: &SanitizeUrl) -> String {
    // `parse_fragment` parses into the `<body>` of a real document, where a
    // `<frameset>` start tag seen while the "frameset-ok" flag is still set
    // replaces the whole body. The HTML fragment parsing algorithm (and thus
    // `ammonia`) always ignores it. A leading `<wbr>` clears "frameset-ok",
    // which makes every `<frameset>` ignored, and changes nothing else.
    let guarded = contains_frameset_tag(html).then(|| format!("{FRAMESET_GUARD}{html}"));
    let input = guarded.as_deref().unwrap_or(html);

    let dom = match pdfc_sanitize::parse_fragment(input, &LIMITS) {
        Ok(dom) => dom,
        Err(_) => return encode_minimal(html),
    };
    let Some(body) = dom.body() else {
        return String::new();
    };
    let mut first_child = dom.first_child(body);
    if guarded.is_some() {
        let guard = first_child.expect("the frameset guard is the first child of the body");
        assert!(
            dom.element(guard).is_some_and(|e| e.name == Name::WBR),
            "the first child of the body must be the frameset guard"
        );
        first_child = dom.next_sibling(guard);
    }

    let mut serializer = Serializer {
        dom: &dom,
        sanitize_url,
        out: String::with_capacity(html.len()),
        attrs: Vec::new(),
        drops: Vec::new(),
    };
    serializer.walk(first_child);
    serializer.out
}

/// Markup prepended to inputs containing a `<frameset>` start tag; see
/// [`sanitize_html`].
const FRAMESET_GUARD: &str = "<wbr>";

/// Whether `html` may contain a `<frameset>` start tag (ASCII
/// case-insensitive; false positives only cost the [`FRAMESET_GUARD`]).
fn contains_frameset_tag(html: &str) -> bool {
    const NAME: &[u8] = b"frameset";
    let bytes = html.as_bytes();
    html.match_indices('<').any(|(index, _)| {
        bytes
            .get(index + 1..index + 1 + NAME.len())
            .is_some_and(|name| name.eq_ignore_ascii_case(NAME))
    })
}

/// What happens to an element and its subtree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    /// Serialize the element (with filtered attributes) and its children.
    Keep,
    /// Skip the element's tags but process its children.
    Unwrap,
    /// Skip the element and its whole subtree.
    Drop,
}

/// How an attribute value takes part in URL rewriting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UrlKind {
    /// Not a URL attribute (or an absolute URL with an allowed scheme).
    None,
    /// A URL attribute holding a relative URL, rewritten by [`SanitizeUrl`].
    Relative,
    /// A `srcset` attribute whose candidates all passed validation.
    Srcset,
}

/// An attribute that survived the allow-list, pending rewriting.
#[derive(Debug)]
struct KeptAttr<'dom> {
    name: &'dom str,
    value: Cow<'dom, str>,
    url: UrlKind,
}

/// Classification of a URL attribute value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UrlClass {
    /// Absolute URL with an allowed scheme: kept as is.
    Allowed,
    /// Relative URL: kept, then rewritten by [`SanitizeUrl`].
    Relative,
    /// Disallowed scheme or unparsable URL: the attribute is removed.
    Rejected,
}

/// One open level of the iterative tree walk.
struct Frame<'dom> {
    /// Next child to visit at this level.
    next: Option<NodeId>,
    /// End tag to write once all children are visited (`None` when unwrapped).
    close: Option<&'dom str>,
}

/// Single-pass policy walker and HTML serializer.
struct Serializer<'dom, 'url> {
    dom: &'dom Dom,
    sanitize_url: &'url SanitizeUrl,
    out: String,
    /// Scratch list of the current element's attributes (reused).
    attrs: Vec<KeptAttr<'dom>>,
    /// Scratch list of attribute indices to drop (reused).
    drops: Vec<usize>,
}

impl<'dom> Serializer<'dom, '_> {
    /// Serializes `first` and its following siblings, sanitized, without
    /// recursion.
    fn walk(&mut self, first: Option<NodeId>) {
        let dom = self.dom;
        let mut stack: Vec<Frame<'dom>> = vec![Frame {
            next: first,
            close: None,
        }];

        // Every step either visits one node or pops one frame, and at most
        // one frame is pushed per visited node, so the walk ends within
        // `2 * node_count + 1` steps.
        let max_steps = dom.node_count().saturating_mul(2).saturating_add(1);
        for _ in 0..max_steps {
            let Some(frame) = stack.last_mut() else {
                break;
            };
            let Some(id) = frame.next else {
                if let Some(Frame {
                    close: Some(name), ..
                }) = stack.pop()
                {
                    self.out.push_str("</");
                    self.out.push_str(name);
                    self.out.push('>');
                }
                continue;
            };
            frame.next = dom.next_sibling(id);

            match &dom.node(id).kind {
                NodeKind::Text(text) => push_escaped(&mut self.out, text, false),
                NodeKind::Element(element) => match classify_element(dom, element) {
                    Action::Drop => {}
                    Action::Unwrap => stack.push(Frame {
                        next: dom.first_child(id),
                        close: None,
                    }),
                    Action::Keep => {
                        let name = dom.name_text(element.name);
                        self.write_start_tag(element, name);
                        if !is_void_element(element.name) {
                            stack.push(Frame {
                                next: dom.first_child(id),
                                close: Some(name),
                            });
                        }
                    }
                },
                // Comments are stripped; documents, fragments and doctypes
                // never appear inside the body.
                NodeKind::Comment(_)
                | NodeKind::Doctype(_)
                | NodeKind::Document
                | NodeKind::Fragment => {}
            }
        }
        assert!(stack.is_empty(), "tree walk exceeded its step bound");
    }

    /// Writes `<name attrs...>` for a kept HTML element.
    fn write_start_tag(&mut self, element: &'dom Element, name: &'dom str) {
        self.collect_attributes(element);
        self.out.push('<');
        self.out.push_str(name);
        for attr in &self.attrs {
            self.out.push(' ');
            self.out.push_str(attr.name);
            self.out.push_str("=\"");
            push_escaped(&mut self.out, &attr.value, true);
            self.out.push('"');
        }
        self.out.push('>');
    }

    /// Fills `self.attrs` with the filtered and rewritten attributes of
    /// `element`, in the order `ammonia` would serialize them.
    fn collect_attributes(&mut self, element: &'dom Element) {
        let dom = self.dom;
        let tag = element.name;
        self.attrs.clear();
        self.drops.clear();

        // 1. Allow-list and URL scheme checks (`ammonia`'s `clean_child`),
        //    order-preserving.
        for attr in &element.attrs {
            if let Some(kept) = filter_attribute(dom, tag, attr) {
                self.attrs.push(kept);
            }
        }

        // 2. Forced `rel` on links.
        if tag == Name::A {
            self.attrs.push(KeptAttr {
                name: "rel",
                value: Cow::Borrowed(LINK_REL),
                url: UrlKind::None,
            });
        }

        // 3. `id` prefixing.
        for attr in &mut self.attrs {
            if attr.name == "id" && !attr.value.starts_with(ID_PREFIX) {
                attr.value = Cow::Owned(format!("{ID_PREFIX}{}", attr.value));
            }
        }

        // 4. Relative URL rewriting. Attributes whose URL is rejected are
        //    removed with `swap_remove` in reverse index order, exactly as
        //    `ammonia` does, which determines the serialized attribute order.
        for (index, attr) in self.attrs.iter_mut().enumerate() {
            let rewritten = match attr.url {
                UrlKind::None => continue,
                UrlKind::Relative => self.sanitize_url.evaluate(&attr.value).map(Cow::into_owned),
                UrlKind::Srcset => rewrite_srcset(&attr.value, self.sanitize_url),
            };
            match rewritten {
                Some(value) => attr.value = Cow::Owned(value),
                None => self.drops.push(index),
            }
        }
        for &index in self.drops.iter().rev() {
            self.attrs.swap_remove(index);
        }

        // 5. Class filtering.
        if let Some(allowed) = allowed_classes(tag) {
            for attr in &mut self.attrs {
                if attr.name == "class" {
                    attr.value = Cow::Owned(filter_classes(&attr.value, allowed));
                }
            }
        }
    }
}

/// Decides what to do with an element. Kept ancestors are always HTML
/// elements, so the namespace checks only need the element itself.
fn classify_element(dom: &Dom, element: &Element) -> Action {
    let name = element.name;
    // `ammonia`'s `clean_content_tags` match the local name in any namespace.
    if name == Name::SCRIPT || name == Name::STYLE {
        return Action::Drop;
    }
    match element.ns {
        // The only way from HTML into SVG or MathML is through `<svg>` or
        // `<math>`; neither is allowed, so both are unwrapped and every
        // foreign element inside is removed with its content.
        Namespace::Svg if name == Name::SVG => Action::Unwrap,
        Namespace::MathMl if name == Name::MATH => Action::Unwrap,
        Namespace::Svg | Namespace::MathMl => Action::Drop,
        Namespace::Html if is_allowed_tag(name) => Action::Keep,
        // `<template>` contents are never part of the serialized tree.
        Namespace::Html if name == Name::TEMPLATE => Action::Drop,
        Namespace::Html if is_foreign_element_name(dom.name_text(name)) => Action::Drop,
        Namespace::Html => Action::Unwrap,
    }
}

/// Whether an HTML element is allowed (`ammonia` defaults plus `input`,
/// `picture`, `section` and `source`).
fn is_allowed_tag(name: Name) -> bool {
    matches!(
        name,
        Name::A
            | Name::ABBR
            | Name::ACRONYM
            | Name::AREA
            | Name::ARTICLE
            | Name::ASIDE
            | Name::B
            | Name::BDI
            | Name::BDO
            | Name::BLOCKQUOTE
            | Name::BR
            | Name::CAPTION
            | Name::CENTER
            | Name::CITE
            | Name::CODE
            | Name::COL
            | Name::COLGROUP
            | Name::DATA
            | Name::DD
            | Name::DEL
            | Name::DETAILS
            | Name::DFN
            | Name::DIV
            | Name::DL
            | Name::DT
            | Name::EM
            | Name::FIGCAPTION
            | Name::FIGURE
            | Name::FOOTER
            | Name::H1
            | Name::H2
            | Name::H3
            | Name::H4
            | Name::H5
            | Name::H6
            | Name::HEADER
            | Name::HGROUP
            | Name::HR
            | Name::I
            | Name::IMG
            | Name::INPUT
            | Name::INS
            | Name::KBD
            | Name::LI
            | Name::MAP
            | Name::MARK
            | Name::NAV
            | Name::OL
            | Name::P
            | Name::PICTURE
            | Name::PRE
            | Name::Q
            | Name::RP
            | Name::RT
            | Name::RTC
            | Name::RUBY
            | Name::S
            | Name::SAMP
            | Name::SECTION
            | Name::SMALL
            | Name::SOURCE
            | Name::SPAN
            | Name::STRIKE
            | Name::STRONG
            | Name::SUB
            | Name::SUMMARY
            | Name::SUP
            | Name::TABLE
            | Name::TBODY
            | Name::TD
            | Name::TH
            | Name::THEAD
            | Name::TIME
            | Name::TR
            | Name::TT
            | Name::U
            | Name::UL
            | Name::VAR
            | Name::WBR
    )
}

/// Allowed elements that `html5ever` serializes without children or end tag.
fn is_void_element(name: Name) -> bool {
    matches!(
        name,
        Name::AREA
            | Name::BR
            | Name::COL
            | Name::HR
            | Name::IMG
            | Name::INPUT
            | Name::SOURCE
            | Name::WBR
    )
}

/// Whether `ammonia` considers an HTML element with this name out of place.
fn is_foreign_element_name(name: &str) -> bool {
    FOREIGN_ELEMENT_NAMES.binary_search(&name).is_ok()
}

/// Whether `attr` is allowed on the HTML element `tag` (generic attributes
/// plus per-tag attributes; `class` is handled separately).
fn is_allowed_attribute(dom: &Dom, tag: Name, attr: Name) -> bool {
    if matches!(attr, Name::LANG | Name::TITLE | Name::ALIGN) {
        return true;
    }
    match tag {
        Name::A => {
            matches!(attr, Name::HREF | Name::HREFLANG | Name::ID | Name::TARGET)
                || (!attr.is_static() && dom.name_text(attr) == "aria-label")
        }
        Name::BDO => attr == Name::DIR,
        Name::BLOCKQUOTE | Name::Q => attr == Name::CITE,
        Name::COL | Name::COLGROUP => matches!(attr, Name::CHAR | Name::CHAROFF | Name::SPAN),
        Name::DEL | Name::INS => matches!(attr, Name::CITE | Name::DATETIME),
        Name::H1 | Name::H2 | Name::H3 | Name::H4 | Name::H5 | Name::H6 | Name::LI => {
            attr == Name::ID
        }
        Name::HR => matches!(attr, Name::SIZE | Name::WIDTH),
        Name::IMG => matches!(attr, Name::ALT | Name::HEIGHT | Name::SRC | Name::WIDTH),
        Name::INPUT => matches!(attr, Name::CHECKED | Name::DISABLED | Name::TYPE),
        Name::OL => attr == Name::START,
        Name::SOURCE => matches!(attr, Name::MEDIA | Name::SRCSET),
        Name::TABLE => matches!(attr, Name::CHAR | Name::CHAROFF | Name::SUMMARY),
        Name::TBODY | Name::TFOOT | Name::THEAD | Name::TR => {
            matches!(attr, Name::CHAR | Name::CHAROFF)
        }
        Name::TD => matches!(
            attr,
            Name::CHAR | Name::CHAROFF | Name::COLSPAN | Name::HEADERS | Name::ROWSPAN
        ),
        Name::TH => matches!(
            attr,
            Name::CHAR
                | Name::CHAROFF
                | Name::COLSPAN
                | Name::HEADERS
                | Name::ROWSPAN
                | Name::SCOPE
        ),
        _ => false,
    }
}

/// Whether the attribute holds a URL (`ammonia`'s `is_url_attr`, restricted
/// to HTML elements).
fn is_url_attribute(tag: Name, attr: Name) -> bool {
    match attr {
        Name::HREF | Name::SRC | Name::SRCSET => true,
        Name::CITE => matches!(tag, Name::BLOCKQUOTE | Name::Q | Name::INS | Name::DEL),
        Name::ACTION => tag == Name::FORM,
        Name::DATA => tag == Name::OBJECT,
        Name::FORMACTION => matches!(tag, Name::BUTTON | Name::INPUT),
        Name::PING => tag == Name::A,
        Name::POSTER => tag == Name::VIDEO,
        _ => false,
    }
}

/// Classes allowed on `tag`, or `None` when `class` is not allowed at all.
fn allowed_classes(tag: Name) -> Option<&'static [&'static str]> {
    match tag {
        Name::CODE => Some(&CODE_CLASSES),
        Name::SECTION => Some(&SECTION_CLASSES),
        Name::DIV => Some(&DIV_CLASSES),
        Name::P => Some(&P_CLASSES),
        _ => None,
    }
}

/// Applies the allow-list and URL checks to one attribute of a kept element.
fn filter_attribute<'dom>(
    dom: &'dom Dom,
    tag: Name,
    attr: &'dom Attribute,
) -> Option<KeptAttr<'dom>> {
    // The HTML parser only puts namespaced attributes on foreign elements,
    // which are never kept.
    if attr.ns != AttrNamespace::None {
        return None;
    }
    let value = attr.value.as_str();
    let url = if !is_allowed_attribute(dom, tag, attr.name) {
        // Disallowed `class` attributes survive on tags with allowed
        // classes; the classes themselves are filtered later.
        if attr.name != Name::CLASS || allowed_classes(tag).is_none() {
            return None;
        }
        UrlKind::None
    } else if attr.name == Name::SRCSET {
        let all_valid = srcset::parse(value)
            .iter()
            .all(|candidate| classify_url(&candidate.url) != UrlClass::Rejected);
        if !all_valid {
            return None;
        }
        UrlKind::Srcset
    } else if is_url_attribute(tag, attr.name) {
        match classify_url(value) {
            UrlClass::Allowed => UrlKind::None,
            UrlClass::Relative => UrlKind::Relative,
            UrlClass::Rejected => return None,
        }
    } else {
        UrlKind::None
    };
    Some(KeptAttr {
        name: dom.name_text(attr.name),
        value: Cow::Borrowed(value),
        url,
    })
}

/// Classifies a URL as `ammonia` does: parse it, accept allowed schemes,
/// treat "relative URL without a base" as relative and reject the rest.
fn classify_url(value: &str) -> UrlClass {
    // Fast path: the URL parser only trims leading C0 controls and spaces,
    // and a scheme must start with an ASCII letter, so these inputs always
    // fail with `RelativeUrlWithoutBase`.
    if matches!(value.as_bytes().first(), Some(b'#' | b'/' | b'.' | b'?')) {
        return UrlClass::Relative;
    }
    match Url::parse(value) {
        Ok(url) if ALLOWED_URL_SCHEMES.contains(&url.scheme()) => UrlClass::Allowed,
        Ok(_) => UrlClass::Rejected,
        Err(url::ParseError::RelativeUrlWithoutBase) => UrlClass::Relative,
        Err(_) => UrlClass::Rejected,
    }
}

/// Rewrites every relative candidate of a validated `srcset` attribute and
/// re-serializes it; `None` if any relative candidate is rejected.
fn rewrite_srcset(value: &str, sanitize_url: &SanitizeUrl) -> Option<String> {
    let mut rewritten = String::with_capacity(value.len());
    for candidate in srcset::parse(value) {
        let url = match classify_url(&candidate.url) {
            UrlClass::Relative => sanitize_url.evaluate(&candidate.url)?,
            UrlClass::Allowed | UrlClass::Rejected => Cow::Borrowed(candidate.url.as_str()),
        };
        if !rewritten.is_empty() {
            rewritten.push_str(", ");
        }
        rewritten.push_str(&url);
        if let Some(width) = candidate.width {
            // Writing to a `String` cannot fail.
            let _ = write!(rewritten, " {width}w");
        }
        if let Some(density) = candidate.density {
            let _ = write!(rewritten, " {density}x");
        }
    }
    Some(rewritten)
}

/// Keeps only the allowed classes of a `class` attribute value.
fn filter_classes(value: &str, allowed: &[&str]) -> String {
    let mut filtered = String::with_capacity(value.len());
    for class in value.split_ascii_whitespace() {
        if allowed.contains(&class) {
            if !filtered.is_empty() {
                filtered.push(' ');
            }
            filtered.push_str(class);
        }
    }
    filtered
}

/// Appends `text` HTML-escaped as `html5ever` 0.40 does: `&`, `<`, `>` and
/// U+00A0 always, and `"` in attribute values.
fn push_escaped(out: &mut String, text: &str, attribute: bool) {
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut index = 0;
    while index < bytes.len() {
        let (replacement, width) = match bytes[index] {
            b'&' => ("&amp;", 1),
            b'<' => ("&lt;", 1),
            b'>' => ("&gt;", 1),
            b'"' if attribute => ("&quot;", 1),
            // U+00A0 is encoded as C2 A0; both bytes are never part of any
            // other character's encoding at this position.
            0xC2 if bytes.get(index + 1) == Some(&0xA0) => ("&nbsp;", 2),
            _ => {
                index += 1;
                continue;
            }
        };
        out.push_str(&text[start..index]);
        out.push_str(replacement);
        index += width;
        start = index;
    }
    out.push_str(&text[start..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    const GITHUB: &str = "https://github.com/rust-lang/crates.io";
    const REL: &str = "rel=\"nofollow noopener noreferrer\"";

    /// Sanitizes `html` without a repository URL.
    fn clean(html: &str) -> String {
        sanitize_html(html, &SanitizeUrl::new(None, ""))
    }

    /// Sanitizes `html` for a README at the root of a GitHub repository.
    fn clean_github(html: &str) -> String {
        sanitize_html(html, &SanitizeUrl::new(Some(GITHUB), ""))
    }

    #[test]
    fn removes_script_style_and_comments() {
        let html =
            "<p>a</p><script>alert(1)</script><style>p { color: red }</style><!-- note --><p>b</p>";
        assert_eq!(clean(html), "<p>a</p><p>b</p>");
    }

    #[test]
    fn unwraps_disallowed_elements() {
        let html = "<iframe src=\"https://evil.example\">alert('x')</iframe><unknown-tag>kept</unknown-tag><form><button>b</button></form>";
        assert_eq!(clean(html), "alert('x')keptb");
    }

    #[test]
    fn removes_event_handlers_and_unknown_attributes() {
        let html = "<img src=\"https://x.y/a.png\" onerror=\"alert(1)\"><a href=\"https://x.y\" onclick=\"alert(1)\" style=\"color:red\">a</a>";
        assert_eq!(
            clean(html),
            format!("<img src=\"https://x.y/a.png\"><a href=\"https://x.y\" {REL}>a</a>")
        );
        let html = "<input type=\"checkbox\" checked disabled name=\"n\" value=\"v\"><ol start=\"3\" type=\"a\"><li>x</li></ol>";
        assert_eq!(
            clean(html),
            "<input type=\"checkbox\" checked=\"\" disabled=\"\"><ol start=\"3\"><li>x</li></ol>"
        );
    }

    #[test]
    fn removes_urls_with_disallowed_schemes() {
        for href in [
            "javascript:alert(1)",
            "jav&#x09;ascript:alert(1)",
            " JAVASCRIPT:alert(1)",
            "&#1;javascript:alert(1)",
            "vbscript:x",
            "data:text/html,x",
        ] {
            let html = format!("<a href=\"{href}\">a</a><img src=\"{href}\">");
            let expected = format!("<a {REL}>a</a><img>");
            assert_eq!(clean(&html), expected, "{href}");
            assert_eq!(clean_github(&html), expected, "{href}");
        }
    }

    #[test]
    fn keeps_only_direct_text_of_svg_and_math() {
        let html = "<svg><style><img src=x onerror=alert(1)></style>direct text<circle/><a href=\"https://x.y\">svg link</a></svg>";
        assert_eq!(clean(html), "<img>direct text");
        assert_eq!(
            clean_github(html),
            format!("<img src=\"{GITHUB}/blob/HEAD/x\">direct text")
        );

        let html = "<math><mtext><table><mglyph><style><img src=x onerror=alert(1)>";
        assert_eq!(clean(html), "");
        let html = "<svg><foreignObject><p>x</p></foreignObject></svg><math><mi>y</mi></math>";
        assert_eq!(clean(html), "");
    }

    /// `MathML` `mi` and `annotation-xml` and SVG `foreignObject`, `desc` and
    /// `title` are "special" elements in the HTML standard, so a `<dt>` or
    /// `<dd>` start tag inside them does not close an enclosing `<dt>`/`<dd>`.
    /// (`html5ever` 0.40, used by `ammonia`, closes it and keeps `b`.)
    #[test]
    fn follows_the_standard_inside_foreign_special_elements() {
        assert_eq!(clean("<dt><math><mi>a<dt>b"), "<dt></dt>");
        assert_eq!(
            clean("<dl><dt>a<math><mi><dd>b</dd></mi></math>c</dl>"),
            "<dl><dt>ac</dt></dl>"
        );
    }

    #[test]
    fn removes_template_contents() {
        assert_eq!(
            clean("<template><p>t</p><script>x</script></template>after"),
            "after"
        );
    }

    /// The parser runs with scripting disabled, so `<noscript>` content is
    /// markup (like `DOMParser`), not raw text as in `ammonia`. Either way no
    /// `noscript` element reaches the output.
    #[test]
    fn parses_noscript_content_as_markup() {
        let html = "<noscript><p title=\"</noscript><img src=x onerror=alert(1)>\"></noscript>";
        assert_eq!(
            clean(html),
            "<p title=\"&lt;/noscript&gt;&lt;img src=x onerror=alert(1)&gt;\"></p>"
        );
    }

    #[test]
    fn filters_classes() {
        let html = "<p class=\"markdown-alert-title evil\">a</p><p class=\"evil\">b</p><div class=\"markdown-alert markdown-alert-tip x\">c</div><code class=\"language-rust language-evil\">d</code><section class=\"footnotes x\">e</section><span class=\"any\">f</span>";
        assert_eq!(
            clean(html),
            "<p class=\"markdown-alert-title\">a</p><p class=\"\">b</p><div class=\"markdown-alert markdown-alert-tip\">c</div><code class=\"language-rust\">d</code><section class=\"footnotes\">e</section><span>f</span>"
        );
    }

    #[test]
    fn prefixes_ids() {
        let html = "<h1 id=\"intro\">a</h1><h2 id=\"user-content-b\">b</h2><a id=\"c\" name=\"c\">c</a><li id=\"d\">d</li><p id=\"e\">e</p>";
        assert_eq!(
            clean(html),
            format!(
                "<h1 id=\"user-content-intro\">a</h1><h2 id=\"user-content-b\">b</h2><a id=\"user-content-c\" {REL}>c</a><li id=\"user-content-d\">d</li><p>e</p>"
            )
        );
    }

    #[test]
    fn forces_link_rel() {
        let html = "<a href=\"https://x.y\" rel=\"opener\" target=\"_blank\" aria-label=\"Label\" hreflang=\"en\" title=\"t\">x</a>";
        assert_eq!(
            clean(html),
            format!(
                "<a href=\"https://x.y\" target=\"_blank\" aria-label=\"Label\" hreflang=\"en\" title=\"t\" {REL}>x</a>"
            )
        );
    }

    #[test]
    fn rewrites_relative_urls() {
        let html = "<a href=\"foo.md\">link</a><img src=\"img.png\"><img src=\"logo.svg\"><a href=\"#fn-1\">1</a><a href=\"::std::vec\">r</a><a href=\"/abs\">abs</a>";
        assert_eq!(
            clean(html),
            format!(
                "<a {REL}>link</a><img><img><a href=\"#user-content-fn-1\" {REL}>1</a><a {REL}>r</a><a {REL}>abs</a>"
            )
        );
        assert_eq!(
            clean_github(html),
            format!(
                "<a href=\"{GITHUB}/blob/HEAD/foo.md\" {REL}>link</a><img src=\"{GITHUB}/raw/HEAD/img.png\"><img src=\"{GITHUB}/raw/HEAD/logo.svg?sanitize=true\"><a href=\"#user-content-fn-1\" {REL}>1</a><a {REL}>r</a><a href=\"{GITHUB}/blob/HEAD/abs\" {REL}>abs</a>"
            )
        );
    }

    #[test]
    fn rewrites_srcset() {
        let html = "<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"dark.png 1x, https://x.y/l.png 2x\"><img src=\"light.png\" alt=\"logo\"></picture>";
        assert_eq!(
            clean(html),
            "<picture><source media=\"(prefers-color-scheme: dark)\"><img alt=\"logo\"></picture>"
        );
        assert_eq!(
            clean_github(html),
            format!(
                "<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"{GITHUB}/raw/HEAD/dark.png 1x, https://x.y/l.png 2x\"><img src=\"{GITHUB}/raw/HEAD/light.png\" alt=\"logo\"></picture>"
            )
        );
    }

    #[test]
    fn drops_srcset_with_any_rejected_candidate() {
        let html = "<source srcset=\"a.png 100w, javascript:x 200w\"><source srcset=\"::a 1x\"><source srcset=\"a.png 1x 2x, b.png 0w, c.png 1.5x\">";
        assert_eq!(clean(html), "<source><source><source>");
        assert_eq!(
            clean_github(html),
            format!("<source><source><source srcset=\"{GITHUB}/raw/HEAD/c.png 1.5x\">")
        );
    }

    #[test]
    fn escapes_text_and_attribute_values() {
        let html = "<p title='Option<T> & \"quoted\" &nbsp;x'>a &amp; b &lt; c &gt; d&nbsp;e</p>";
        assert_eq!(
            clean(html),
            "<p title=\"Option&lt;T&gt; &amp; &quot;quoted&quot; &nbsp;x\">a &amp; b &lt; c &gt; d&nbsp;e</p>"
        );
    }

    #[test]
    fn foster_parents_misplaced_table_content() {
        assert_eq!(
            clean("<table><tr><td>a</td></tr><p>foster</p></table>"),
            "<p>foster</p><table><tbody><tr><td>a</td></tr></tbody></table>"
        );
    }

    #[test]
    fn ignores_frameset() {
        assert_eq!(
            clean("<frameset><frame src=\"x\"></frameset>body text<p>kept</p>"),
            "body text<p>kept</p>"
        );
        assert_eq!(clean("</i><FrameSet>a<wbr>b"), "a<wbr>b");
        assert_eq!(clean("<wbr><p>x</p>"), "<wbr><p>x</p>");
    }

    #[test]
    fn detects_frameset_tags() {
        assert!(contains_frameset_tag("<frameset>"));
        assert!(contains_frameset_tag("a <FRAMESET rows=2>"));
        assert!(!contains_frameset_tag("frameset"));
        assert!(!contains_frameset_tag("<frame>"));
        assert!(!contains_frameset_tag("<framese"));
        assert!(!contains_frameset_tag("é<"));
    }

    #[test]
    fn escapes_input_exceeding_the_limits() {
        let attributes: String = (0..=MAX_ATTRIBUTES_PER_ELEMENT)
            .map(|i| format!(" a{i}=x"))
            .collect();
        let html = format!("<p{attributes}>x</p>");
        assert_eq!(clean(&html), encode_minimal(&html));
    }
}
