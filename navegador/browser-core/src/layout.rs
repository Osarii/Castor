//! Bounded block and inline text layout for the static-page prototype.
use thiserror::Error;

use crate::{
    dom::{Document, NodeId, NodeKind},
    images::{ImageLimits, decode_image},
    network::ResourceType,
    style::{Color, ComputedStyle, Display},
    subresources::LoadedSubresource,
};
use url::Url;

#[derive(Clone, Debug, PartialEq)]
pub enum PaintKind {
    Background(Color),
    Text {
        content: String,
        color: Color,
        font_size_px: u16,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaintBox {
    pub node: NodeId,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub kind: PaintKind,
}

#[derive(Clone, Debug)]
pub struct LayoutLimits {
    pub max_boxes: usize,
    pub max_depth: usize,
    pub max_height: f32,
}

impl Default for LayoutLimits {
    fn default() -> Self {
        Self {
            max_boxes: 50_000,
            max_depth: 128,
            max_height: 1_000_000.0,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LayoutError {
    #[error("estilos no corresponden al DOM")]
    StyleCount,
    #[error("layout supera el límite de cajas")]
    TooManyBoxes,
    #[error("layout supera la profundidad permitida")]
    TooDeep,
    #[error("layout supera la altura permitida")]
    TooTall,
}

#[derive(Debug)]
pub struct Layout {
    pub boxes: Vec<PaintBox>,
    pub height: f32,
}

/// UI-neutral drawing instruction derived from the document, style and layout.
#[derive(Clone, Debug, PartialEq)]
pub enum PaintCommand {
    Fill {
        rect: PaintRect,
        color: Color,
    },
    Border {
        rect: PaintRect,
        color: Color,
        width: f32,
    },
    Text {
        rect: PaintRect,
        content: String,
        color: Color,
        font_size_px: u16,
        link: Option<Url>,
    },
    Image {
        rect: PaintRect,
        url: Url,
        width: u32,
        height: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub struct PaintList {
    pub commands: Vec<PaintCommand>,
}

#[derive(Clone, Debug)]
pub struct PaintLimits {
    pub max_commands: usize,
    pub max_coordinate: f32,
}

impl Default for PaintLimits {
    fn default() -> Self {
        Self {
            max_commands: 50_000,
            max_coordinate: 1_000_000.0,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PaintError {
    #[error("pintura supera el límite de comandos")]
    TooManyCommands,
    #[error("coordenada de pintura fuera de límites")]
    InvalidCoordinate,
}

impl PaintList {
    /// Returns the topmost HTTP(S) link covering a finite point in document coordinates.
    pub fn hit_test_link(&self, x: f32, y: f32) -> Option<&Url> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        self.commands
            .iter()
            .rev()
            .find_map(|command| match command {
                PaintCommand::Text {
                    rect,
                    link: Some(url),
                    ..
                } if contains(*rect, x, y) => Some(url),
                _ => None,
            })
    }
}

fn contains(rect: PaintRect, x: f32, y: f32) -> bool {
    rect.width > 0.0
        && rect.height > 0.0
        && x >= rect.x
        && y >= rect.y
        && x < rect.x + rect.width
        && y < rect.y + rect.height
}

/// Builds bounded paint commands independently of any windowing or UI framework.
pub fn build_paint_list(
    document: &Document,
    layout: &Layout,
    styles: &[ComputedStyle],
    resources: &[LoadedSubresource],
    limits: &PaintLimits,
) -> Result<PaintList, PaintError> {
    let mut commands = Vec::new();
    for item in &layout.boxes {
        let idx = item.node.get() as usize;
        let Some(node) = document.node(item.node) else {
            continue;
        };
        let Some(style) = styles.get(idx) else {
            continue;
        };
        let rect = PaintRect {
            x: item.x,
            y: item.y,
            width: item.width,
            height: item.height,
        };
        let add = |commands: &mut Vec<PaintCommand>, command| -> Result<(), PaintError> {
            if commands.len() >= limits.max_commands {
                return Err(PaintError::TooManyCommands);
            }
            if ![rect.x, rect.y, rect.width, rect.height]
                .iter()
                .all(|v| v.is_finite() && v.abs() <= limits.max_coordinate)
            {
                return Err(PaintError::InvalidCoordinate);
            }
            commands.push(command);
            Ok(())
        };
        match &item.kind {
            PaintKind::Background(color) => add(
                &mut commands,
                PaintCommand::Fill {
                    rect,
                    color: *color,
                },
            )?,
            PaintKind::Text {
                content,
                color,
                font_size_px,
            } => {
                let link = ancestor_link(document, item.node);
                add(
                    &mut commands,
                    PaintCommand::Text {
                        rect,
                        content: content.clone(),
                        color: *color,
                        font_size_px: *font_size_px,
                        link,
                    },
                )?;
            }
        }
        if style.border_width_px > 0
            && let Some(color) = style.background
        {
            add(
                &mut commands,
                PaintCommand::Border {
                    rect,
                    color,
                    width: style.border_width_px as f32,
                },
            )?;
        }
        if matches!(&node.kind, NodeKind::Element { name, .. } if name == "img") {
            let src = match &node.kind {
                NodeKind::Element { attributes, .. } => attributes
                    .iter()
                    .find(|(k, _)| k == "src")
                    .map(|(_, v)| v.as_str()),
                _ => None,
            };
            if let Some(url) = src.and_then(|src| document.resolve_link(src))
                && let Some(resource) = resources
                    .iter()
                    .find(|r| r.resource_type == ResourceType::Image && r.url == url)
                && let Ok(image) = decode_image(&resource.response.body, &ImageLimits::default())
            {
                add(
                    &mut commands,
                    PaintCommand::Image {
                        rect,
                        url,
                        width: image.width(),
                        height: image.height(),
                    },
                )?;
            }
        }
    }
    Ok(PaintList { commands })
}

fn ancestor_link(document: &Document, mut id: NodeId) -> Option<Url> {
    loop {
        let node = document.node(id)?;
        if let NodeKind::Element { name, attributes } = &node.kind
            && name == "a"
        {
            return attributes
                .iter()
                .find(|(key, _)| key == "href")
                .and_then(|(_, href)| document.resolve_link(href));
        }
        id = node.parent?;
    }
}

#[derive(Clone, Copy)]
struct Region {
    x: f32,
    y: f32,
    width: f32,
}

struct InlineLayoutContext<'a> {
    document: &'a Document,
    styles: &'a [ComputedStyle],
    region: Region,
    limits: &'a LayoutLimits,
    output: &'a mut Vec<PaintBox>,
}

#[derive(Default)]
struct InlineFlow {
    line: String,
    fragments: Vec<(NodeId, String, ComputedStyle)>,
    x: f32,
    y: f32,
    line_height: f32,
}

impl InlineFlow {
    fn append(&mut self, id: NodeId, style: &ComputedStyle, value: &str) {
        self.line.push_str(value);
        if let Some((last, text, s)) = self.fragments.last_mut()
            && *last == id
            && s == style
        {
            text.push_str(value);
            return;
        }
        self.fragments.push((id, value.to_owned(), style.clone()));
    }
    fn flush(
        &mut self,
        _id: NodeId,
        style: &ComputedStyle,
        region: Region,
        limits: &LayoutLimits,
        output: &mut Vec<PaintBox>,
    ) -> Result<(), LayoutError> {
        if self.line.is_empty() {
            return Ok(());
        }
        let height = self.line_height.max(style.font_size_px.max(1) as f32 * 1.4);
        let mut offset = 0.0;
        for (node, content, fragment_style) in self.fragments.drain(..) {
            let width =
                (content.chars().count() as f32 * fragment_style.font_size_px as f32 * 0.55)
                    .min((region.width - offset).max(0.));
            push(
                output,
                limits,
                PaintBox {
                    node,
                    x: region.x + offset,
                    y: self.y,
                    width,
                    height,
                    kind: PaintKind::Text {
                        content,
                        color: fragment_style.color,
                        font_size_px: fragment_style.font_size_px,
                    },
                },
            )?;
            offset += width;
        }
        self.line.clear();
        self.y += height;
        self.x = 0.0;
        self.line_height = 0.0;
        check_height(self.y, limits)
    }
}

pub fn layout_document(
    document: &Document,
    styles: &[ComputedStyle],
    viewport_width: f32,
    limits: &LayoutLimits,
) -> Result<Layout, LayoutError> {
    if styles.len() != document.len() {
        return Err(LayoutError::StyleCount);
    }
    let mut boxes = Vec::new();
    let width = finite_dimension(viewport_width, 1.0, 100_000.0);
    let height = layout_node(
        document,
        styles,
        document.root(),
        Region {
            x: 0.0,
            y: 0.0,
            width,
        },
        limits,
        &mut boxes,
        0,
    )?;
    Ok(Layout { boxes, height })
}

fn layout_node(
    document: &Document,
    styles: &[ComputedStyle],
    id: NodeId,
    region: Region,
    limits: &LayoutLimits,
    output: &mut Vec<PaintBox>,
    depth: usize,
) -> Result<f32, LayoutError> {
    if depth > limits.max_depth {
        return Err(LayoutError::TooDeep);
    }
    let Some(node) = document.node(id) else {
        return Ok(region.y);
    };
    let style = &styles[id.get() as usize];
    if style.display == Display::None {
        return Ok(region.y);
    }
    if let NodeKind::Text(text) = &node.kind {
        let mut flow = InlineFlow {
            x: 0.0,
            y: region.y,
            ..InlineFlow::default()
        };
        append_text(id, text, style, region, limits, output, &mut flow)?;
        flow.flush(id, style, region, limits, output)?;
        return Ok(flow.y);
    }

    // Inline descendants join text siblings in the nearest block's line flow.
    let block = style.display == Display::Block || matches!(node.kind, NodeKind::Document);
    if !block {
        return Ok(region.y);
    }
    let margin = style.margin_px as f32;
    let padding = style.padding_px as f32;
    let border = style.border_width_px as f32;
    let outer_x = region.x + margin;
    let outer_width = (region.width - 2.0 * margin).max(1.0);
    let specified = style
        .width_px
        .map(|w| w as f32)
        .unwrap_or(outer_width - 2.0 * (padding + border));
    let content_width = (specified - 2.0 * (padding + border)).clamp(1.0, outer_width.max(1.0));
    let x = outer_x
        + padding
        + border
        + if style.width_px.is_some() {
            ((outer_width - specified).max(0.0)) / 2.0
        } else {
            0.0
        };
    let y = region.y + margin;
    let bg_index = if let Some(color) = style.background {
        let index = output.len();
        push(
            output,
            limits,
            PaintBox {
                node: id,
                x: outer_x,
                y,
                width: outer_width,
                height: 0.0,
                kind: PaintKind::Background(color),
            },
        )?;
        Some(index)
    } else {
        None
    };
    let content_region = Region {
        x,
        y: y + padding + border,
        width: content_width,
    };
    let mut cursor = content_region.y;
    let mut flow = InlineFlow {
        x: 0.0,
        y: cursor,
        ..InlineFlow::default()
    };
    for child in document.children(id) {
        let child_node = document.node(child);
        let child_style = &styles[child.get() as usize];
        if child_style.display == Display::None {
            continue;
        }
        if matches!(child_node.map(|n| &n.kind), Some(NodeKind::Text(_)))
            || child_style.display == Display::Inline
        {
            if let Some(NodeKind::Text(text)) = child_node.map(|n| &n.kind) {
                append_text(
                    child,
                    text,
                    child_style,
                    content_region,
                    limits,
                    output,
                    &mut flow,
                )?;
            } else {
                let mut context = InlineLayoutContext {
                    document,
                    styles,
                    region: content_region,
                    limits,
                    output,
                };
                layout_inline_subtree(&mut context, child, depth + 1, &mut flow)?;
            }
        } else {
            flow.flush(id, style, content_region, limits, output)?;
            cursor = flow.y;
            cursor = layout_node(
                document,
                styles,
                child,
                Region {
                    y: cursor,
                    ..content_region
                },
                limits,
                output,
                depth + 1,
            )?;
            flow = InlineFlow {
                x: 0.0,
                y: cursor,
                ..InlineFlow::default()
            };
        }
    }
    flow.flush(id, style, content_region, limits, output)?;
    cursor = flow.y;
    let content_height = style
        .height_px
        .map(|h| h as f32)
        .unwrap_or(cursor - content_region.y);
    let bottom = content_region.y + content_height + padding + border + margin;
    if let Some(index) = bg_index {
        output[index].height = (bottom - y - margin).max(0.0);
    }
    check_height(bottom, limits)?;
    Ok(bottom)
}

fn layout_inline_subtree(
    context: &mut InlineLayoutContext<'_>,
    id: NodeId,
    depth: usize,
    flow: &mut InlineFlow,
) -> Result<(), LayoutError> {
    if depth > context.limits.max_depth {
        return Err(LayoutError::TooDeep);
    }
    let node = context.document.node(id).ok_or(LayoutError::TooDeep)?;
    let style = &context.styles[id.get() as usize];
    if style.display == Display::None {
        return Ok(());
    }
    if let NodeKind::Text(text) = &node.kind {
        return append_text(
            id,
            text,
            style,
            context.region,
            context.limits,
            context.output,
            flow,
        );
    }
    for child in context.document.children(id) {
        layout_inline_subtree(context, child, depth + 1, flow)?;
    }
    Ok(())
}

fn append_text(
    id: NodeId,
    raw: &str,
    style: &ComputedStyle,
    region: Region,
    limits: &LayoutLimits,
    output: &mut Vec<PaintBox>,
    flow: &mut InlineFlow,
) -> Result<(), LayoutError> {
    let font = style.font_size_px.max(1) as f32;
    let capacity = (region.width / (font * 0.55)).floor().max(1.0) as usize;
    let line_height = font * 1.4;
    for word in raw.split_whitespace() {
        let word_chars = word.chars().count();
        let used = flow.line.chars().count();
        if used > 0 && used.saturating_add(1).saturating_add(word_chars) > capacity {
            flow.line_height = flow.line_height.max(line_height);
            flow.flush(id, style, region, limits, output)?;
        }
        if !flow.line.is_empty() {
            flow.append(id, style, " ");
        }
        let mut remaining = word;
        while remaining.chars().count() > capacity.saturating_sub(flow.line.chars().count()).max(1)
        {
            let room = capacity.saturating_sub(flow.line.chars().count()).max(1);
            let split = remaining
                .char_indices()
                .nth(room)
                .map(|(i, _)| i)
                .unwrap_or(remaining.len());
            flow.append(id, style, &remaining[..split]);
            flow.line_height = flow.line_height.max(line_height);
            flow.flush(id, style, region, limits, output)?;
            remaining = &remaining[split..];
        }
        flow.append(id, style, remaining);
        flow.line_height = flow.line_height.max(line_height);
    }
    Ok(())
}

fn finite_dimension(value: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    }
}
fn push(
    output: &mut Vec<PaintBox>,
    limits: &LayoutLimits,
    item: PaintBox,
) -> Result<(), LayoutError> {
    if output.len() >= limits.max_boxes {
        return Err(LayoutError::TooManyBoxes);
    }
    output.push(item);
    Ok(())
}
fn check_height(height: f32, limits: &LayoutLimits) -> Result<(), LayoutError> {
    if !height.is_finite() || height > limits.max_height {
        Err(LayoutError::TooTall)
    } else {
        Ok(())
    }
}
