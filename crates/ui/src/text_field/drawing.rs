use gpui::{
    App, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, ShapedLine, Style, TextAlign, TextRun, UnderlineStyle,
    Window, fill, point, px, relative, size,
};

use super::{Layout, TextField};
use crate::theme;

const CURSOR_WIDTH: Pixels = px(1.);

pub struct TextLine {
    pub field: Entity<TextField>,
}

impl TextLine {
    fn shape(&self, window: &mut Window, cx: &App) -> ShapedLine {
        let field = self.field.read(cx);
        let style = window.text_style();
        let is_empty = field.content().is_empty();
        let (text, color) = if is_empty {
            (field.placeholder.clone(), theme::line_number().into())
        } else {
            (field.content().to_owned().into(), style.color)
        };
        let marked = field.text.marked().unwrap_or(0..0);
        let parts = [
            (marked.start, false),
            (marked.len(), true),
            (text.len() - marked.end, false),
        ];
        let runs = parts.into_iter().filter(|(length, _)| *length > 0);
        let runs = runs.map(|(len, is_marked)| TextRun {
            len,
            font: style.font(),
            color,
            background_color: None,
            underline: is_marked.then(|| UnderlineStyle {
                thickness: px(1.),
                ..Default::default()
            }),
            strikethrough: None,
        });
        let font_size = style.font_size.to_pixels(window.rem_size());
        let runs: Vec<_> = runs.collect();
        window
            .text_system()
            .shape_line(text, font_size, &runs, None)
    }

    fn find_scroll(&self, line: &ShapedLine, width: Pixels, cx: &App) -> Pixels {
        let field = self.field.read(cx);
        if field.content().is_empty() {
            return Pixels::ZERO;
        }
        let cursor = line.x_for_index(field.text.cursor());
        let last = field.layout.as_ref().map_or(Pixels::ZERO, |it| it.scroll);
        let furthest = (line.width() + CURSOR_WIDTH - width).max(Pixels::ZERO);
        let shown = last.min(cursor).max(cursor + CURSOR_WIDTH - width);
        shown.clamp(Pixels::ZERO, furthest)
    }

    fn paint_selection(&self, layout: &Layout, window: &mut Window, cx: &App) {
        let text = &self.field.read(cx).text;
        let bounds = layout.bounds;
        let x = |offset| bounds.left() + layout.line.x_for_index(offset) - layout.scroll;
        let selection = text.selection();
        if !selection.is_empty() {
            let start = point(x(selection.start), bounds.top());
            let end = point(x(selection.end), bounds.bottom());
            let selected = Bounds::from_corners(start, end);
            window.paint_quad(fill(selected, theme::selection()));
        } else {
            let cursor = if text.content().is_empty() {
                bounds.left()
            } else {
                x(text.cursor())
            };
            let shape = size(CURSOR_WIDTH, bounds.size.height);
            let cursor = Bounds::new(point(cursor, bounds.top()), shape);
            window.paint_quad(fill(cursor, theme::accent()));
        }
    }
}

impl Element for TextLine {
    type RequestLayoutState = ();
    type PrepaintState = Option<Layout>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Layout> {
        let line = self.shape(window, cx);
        let scroll = self.find_scroll(&line, bounds.size.width, cx);
        Some(Layout {
            line,
            bounds,
            scroll,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        layout: &mut Option<Layout>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(layout) = layout.take() else {
            return;
        };
        let focus_handle = self.field.read(cx).focus_handle.clone();
        let input = ElementInputHandler::new(bounds, self.field.clone());
        window.handle_input(&focus_handle, input, cx);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if focus_handle.is_focused(window) {
                self.paint_selection(&layout, window, cx);
            }
            let origin = point(bounds.left() - layout.scroll, bounds.top());
            let height = window.line_height();
            let line = &layout.line;
            line.paint(origin, height, TextAlign::Left, None, window, cx)
                .ok();
        });
        self.field
            .update(cx, |field, _| field.layout = Some(layout));
    }
}
