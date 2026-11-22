//! Small CSS subset for static documents. Unsupported syntax is ignored.
use cssparser::{
    AtRuleParser, CowRcStr, DeclarationParser, ParseError, Parser, ParserState,
    QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, StyleSheetParser,
};

use crate::dom::{Document, NodeKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Display {
    Block,
    Inline,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedStyle {
    pub display: Display,
    pub color: Color,
    pub background: Option<Color>,
    pub font_size_px: u16,
    pub margin_px: u16,
    pub padding_px: u16,
    pub border_width_px: u16,
    pub width_px: Option<u16>,
    pub height_px: Option<u16>,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        Self {
            display: Display::Inline,
            color: Color(48, 55, 51),
            background: None,
            font_size_px: 16,
            margin_px: 0,
            padding_px: 0,
            border_width_px: 0,
            width_px: None,
            height_px: None,
        }
    }
}

impl ComputedStyle {
    fn inherited(parent: &Self) -> Self {
        Self {
            color: parent.color,
            font_size_px: parent.font_size_px,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug)]
struct Declaration {
    name: String,
    value: String,
}

#[derive(Clone, Debug)]
enum Selector {
    Universal,
    Tag(String),
    Class(String),
    Id(String),
}

impl Selector {
    fn parse(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        if raw == "*" {
            return Some(Self::Universal);
        }
        let (kind, name) = if let Some(name) = raw.strip_prefix('#') {
            (2, name)
        } else if let Some(name) = raw.strip_prefix('.') {
            (1, name)
        } else {
            (0, raw)
        };
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return None;
        }
        Some(match kind {
            2 => Self::Id(name.into()),
            1 => Self::Class(name.into()),
            _ => Self::Tag(name.to_ascii_lowercase()),
        })
    }

    fn specificity(&self) -> u16 {
        match self {
            Self::Id(_) => 100,
            Self::Class(_) => 10,
            Self::Tag(_) => 1,
            Self::Universal => 0,
        }
    }

    fn matches(&self, tag: &str, attributes: &[(String, String)]) -> bool {
        match self {
            Self::Universal => true,
            Self::Tag(name) => name == tag,
            Self::Id(id) => attributes
                .iter()
                .any(|(name, value)| name == "id" && value == id),
            Self::Class(class) => attributes.iter().any(|(name, value)| {
                name == "class" && value.split_whitespace().any(|part| part == class)
            }),
        }
    }
}

#[derive(Clone, Debug)]
struct Rule {
    selectors: Vec<Selector>,
    declarations: Vec<Declaration>,
    order: usize,
    media: Option<MediaQuery>,
}

#[derive(Clone, Copy, Debug)]
enum MediaQuery {
    Min(u16),
    Max(u16),
}
impl MediaQuery {
    fn matches(self, width: u16) -> bool {
        match self {
            Self::Min(value) => width >= value,
            Self::Max(value) => width <= value,
        }
    }
}

#[derive(Default)]
pub struct StyleSheet {
    rules: Vec<Rule>,
}

impl StyleSheet {
    pub fn from_document(document: &Document, max_bytes: usize, max_rules: usize) -> Self {
        let mut source = String::new();
        for node in document.nodes() {
            let Some(parent) = node.parent.and_then(|id| document.node(id)) else {
                continue;
            };
            if !matches!(&parent.kind, NodeKind::Element { name, .. } if name == "style") {
                continue;
            }
            if let NodeKind::Text(text) = &node.kind {
                if source.len().saturating_add(text.len()) > max_bytes {
                    return Self::default();
                }
                source.push_str(text);
                source.push('\n');
            }
        }
        Self::parse(&source, max_bytes, max_rules)
    }

    pub fn parse(source: &str, max_bytes: usize, max_rules: usize) -> Self {
        if source.len() > max_bytes {
            return Self::default();
        }
        let mut input = Parser::new(source);
        let mut parser = SheetParser;
        let mut rules = Vec::new();
        for mut rule in StyleSheetParser::new(&mut input, &mut parser).flatten() {
            if rules.len() >= max_rules {
                break;
            }
            rule.order = rules.len();
            rules.push(rule);
        }
        Self { rules }
    }

    /// Parses the bounded inline styles in the document and appends bounded
    /// external stylesheet sources in document order.
    pub fn from_document_and_external(
        document: &Document,
        external_sources: &[String],
        max_bytes: usize,
        max_rules: usize,
    ) -> Self {
        let mut source = String::new();
        for node in document.nodes() {
            let Some(parent) = node.parent.and_then(|id| document.node(id)) else {
                continue;
            };
            if !matches!(&parent.kind, NodeKind::Element { name, .. } if name == "style") {
                continue;
            }
            if let NodeKind::Text(text) = &node.kind {
                if source.len().saturating_add(text.len()) > max_bytes {
                    return Self::default();
                }
                source.push_str(text);
                source.push('\n');
            }
        }
        for external in external_sources {
            if source.len().saturating_add(external.len()) > max_bytes {
                return Self::parse(&source, max_bytes, max_rules);
            }
            source.push_str(external);
            source.push('\n');
        }
        Self::parse(&source, max_bytes, max_rules)
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

pub fn compute_styles(document: &Document, sheet: &StyleSheet) -> Vec<ComputedStyle> {
    compute_styles_at_width(document, sheet, 1024)
}

pub fn compute_styles_at_width(
    document: &Document,
    sheet: &StyleSheet,
    viewport_width_px: u16,
) -> Vec<ComputedStyle> {
    let mut styles = Vec::with_capacity(document.len());
    for node in document.nodes() {
        let parent = node
            .parent
            .and_then(|id| styles.get(id.get() as usize))
            .cloned()
            .unwrap_or_default();
        let mut style = ComputedStyle::inherited(&parent);
        if let NodeKind::Element { name, attributes } = &node.kind {
            style.display = default_display(name);
            let mut matched = Vec::new();
            for rule in &sheet.rules {
                if rule
                    .media
                    .is_some_and(|media| !media.matches(viewport_width_px))
                {
                    continue;
                }
                if let Some(specificity) = rule
                    .selectors
                    .iter()
                    .filter(|selector| selector.matches(name, attributes))
                    .map(Selector::specificity)
                    .max()
                {
                    matched.push((specificity, rule.order, &rule.declarations));
                }
            }
            matched.sort_by_key(|(specificity, order, _)| (*specificity, *order));
            for (_, _, declarations) in matched {
                for declaration in declarations {
                    apply(&mut style, declaration);
                }
            }
            if let Some((_, inline)) = attributes.iter().find(|(key, _)| key == "style") {
                for declaration in parse_declarations(inline) {
                    apply(&mut style, &declaration);
                }
            }
        }
        styles.push(style);
    }
    styles
}

fn default_display(tag: &str) -> Display {
    if matches!(tag, "head" | "script" | "style" | "template" | "noscript") {
        Display::None
    } else if matches!(
        tag,
        "html"
            | "body"
            | "main"
            | "article"
            | "section"
            | "header"
            | "footer"
            | "nav"
            | "div"
            | "p"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "ul"
            | "ol"
            | "li"
            | "table"
            | "tr"
    ) {
        Display::Block
    } else {
        Display::Inline
    }
}

fn apply(style: &mut ComputedStyle, declaration: &Declaration) {
    match declaration.name.as_str() {
        "display" => match declaration.value.as_str() {
            "block" => style.display = Display::Block,
            "inline" => style.display = Display::Inline,
            "none" => style.display = Display::None,
            _ => {}
        },
        "color" => {
            if let Some(value) = parse_color(&declaration.value) {
                style.color = value;
            }
        }
        "background-color" => {
            if let Some(value) = parse_color(&declaration.value) {
                style.background = Some(value);
            }
        }
        "font-size" => {
            if let Some(value) = parse_px(&declaration.value) {
                style.font_size_px = value;
            }
        }
        "margin" => {
            if let Some(value) = parse_px(&declaration.value) {
                style.margin_px = value;
            }
        }
        "padding" => {
            if let Some(value) = parse_px(&declaration.value) {
                style.padding_px = value;
            }
        }
        "border" | "border-width" => {
            if let Some(value) = declaration.value.split_whitespace().find_map(parse_px) {
                style.border_width_px = value;
            }
        }
        "width" => {
            if let Some(value) = parse_px(&declaration.value) {
                style.width_px = Some(value);
            }
        }
        "height" => {
            if let Some(value) = parse_px(&declaration.value) {
                style.height_px = Some(value);
            }
        }
        _ => {}
    }
}

fn parse_px(raw: &str) -> Option<u16> {
    let value = raw.trim().strip_suffix("px")?.trim().parse::<f32>().ok()?;
    (value.is_finite() && (0.0..=1024.0).contains(&value)).then_some(value.round() as u16)
}

fn parse_color(raw: &str) -> Option<Color> {
    let value = raw.trim();
    match value.to_ascii_lowercase().as_str() {
        "black" => return Some(Color(0, 0, 0)),
        "white" => return Some(Color(255, 255, 255)),
        "red" => return Some(Color(255, 0, 0)),
        "green" => return Some(Color(0, 128, 0)),
        "blue" => return Some(Color(0, 0, 255)),
        _ => {}
    }
    let hex = value.strip_prefix('#')?;
    match hex.len() {
        3 => {
            let bytes: Vec<u8> = hex
                .chars()
                .map(|c| c.to_digit(16).map(|n| (n * 17) as u8))
                .collect::<Option<_>>()?;
            Some(Color(bytes[0], bytes[1], bytes[2]))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Color(r, g, b))
        }
        _ => None,
    }
}

fn parse_declarations(source: &str) -> Vec<Declaration> {
    let mut input = Parser::new(source);
    let mut parser = Declarations;
    RuleBodyParser::new(&mut input, &mut parser)
        .filter_map(Result::ok)
        .collect()
}

struct Declarations;

impl<'i> DeclarationParser<'i> for Declarations {
    type Declaration = Declaration;
    type Error = ();
    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        _: &ParserState,
    ) -> Result<Declaration, ParseError<()>> {
        let start = input.position();
        while input.next_including_whitespace().is_ok() {}
        Ok(Declaration {
            name: name.to_ascii_lowercase(),
            value: input.slice_from(start).trim().to_ascii_lowercase(),
        })
    }
}
impl<'i> AtRuleParser<'i> for Declarations {
    type Prelude = ();
    type AtRule = Declaration;
    type Error = ();
}
impl<'i> QualifiedRuleParser<'i> for Declarations {
    type Prelude = ();
    type QualifiedRule = Declaration;
    type Error = ();
}
impl<'i> RuleBodyItemParser<'i, Declaration, ()> for Declarations {
    fn parse_declarations(&self) -> bool {
        true
    }
    fn parse_qualified(&self) -> bool {
        false
    }
}

struct SheetParser;
impl<'i> AtRuleParser<'i> for SheetParser {
    type Prelude = String;
    type AtRule = Rule;
    type Error = ();
    fn parse_prelude(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
    ) -> Result<String, ParseError<()>> {
        if !name.eq_ignore_ascii_case("media") {
            return Err(ParseError::unexpected_token());
        }
        let start = input.position();
        while input.next_including_whitespace().is_ok() {}
        Ok(input.slice_from(start).trim().to_ascii_lowercase())
    }
    fn parse_block(
        &mut self,
        prelude: String,
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<Rule, ParseError<()>> {
        let media = parse_media(&prelude).ok_or_else(ParseError::unexpected_token)?;
        let mut nested = SheetParser;
        let mut parsed = StyleSheetParser::new(input, &mut nested)
            .flatten()
            .take(257)
            .collect::<Vec<_>>();
        if parsed.len() > 256 {
            return Err(ParseError::unexpected_token());
        }
        let mut declarations = Vec::new();
        let mut selectors = Vec::new();
        for rule in parsed.drain(..) {
            selectors.extend(rule.selectors);
            declarations.extend(rule.declarations);
        }
        if selectors.is_empty() {
            return Err(ParseError::unexpected_token());
        }
        Ok(Rule {
            selectors,
            declarations,
            order: 0,
            media: Some(media),
        })
    }
}

fn parse_media(value: &str) -> Option<MediaQuery> {
    let (min, rest) = value
        .strip_prefix("(min-width:")
        .map(|v| (true, v))
        .or_else(|| value.strip_prefix("(max-width:").map(|v| (false, v)))?;
    let width = parse_px(rest.trim().strip_suffix(')')?.trim())?;
    Some(if min {
        MediaQuery::Min(width)
    } else {
        MediaQuery::Max(width)
    })
}
impl<'i> QualifiedRuleParser<'i> for SheetParser {
    type Prelude = String;
    type QualifiedRule = Rule;
    type Error = ();
    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<String, ParseError<()>> {
        let start = input.position();
        while input.next_including_whitespace().is_ok() {}
        Ok(input.slice_from(start).trim().to_owned())
    }
    fn parse_block(
        &mut self,
        prelude: String,
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<Rule, ParseError<()>> {
        let selectors = prelude
            .split(',')
            .filter_map(Selector::parse)
            .collect::<Vec<_>>();
        if selectors.is_empty() {
            return Err(ParseError::unexpected_token());
        }
        let mut parser = Declarations;
        let declarations = RuleBodyParser::new(input, &mut parser)
            .filter_map(Result::ok)
            .collect();
        Ok(Rule {
            selectors,
            declarations,
            order: 0,
            media: None,
        })
    }
}
