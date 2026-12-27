use gpui::{
    App, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, ShapedLine, SharedString, Style, TextAlign, TextRun,
    UnderlineStyle, Window, fill, point, px, relative, size,
};

use super::{
    TextField,
    lines::{CURSOR_WIDTH, Layout, TextLine},
};
use crate::theme;

const MAX_ROWS: usize = 6;

pub struct TextArea {
    pub field: Entity<TextField>,
}

impl TextArea {
    fn lay_out(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &App) -> Layout {
        let field = self.field.read(cx);
        let last = field.layout.as_ref();
        let mut layout = Layout {
            lines: self.shape_lines(window, cx),
            bounds,
            scroll: last.map_or_else(Default::default, |last| last.scroll),
            line_height: window.line_height(),
        };
        if field.content().is_empty() {
            layout.scroll = point(px(0.), px(0.));
        } else {
            layout.follow(field.text.cursor());
        }
        layout
    }

    fn shape_lines(&self, window: &mut Window, cx: &App) -> Vec<TextLine> {
        let field = self.field.read(cx);
        if field.content().is_empty() {
            let shape = shape(field.placeholder.clone(), None, window);
            return vec![TextLine { start: 0, shape }];
        }
        let marked = field.text.marked().unwrap_or(0..0);
        let mut start = 0;
        let lines = field.content().split('\n').map(|text| {
            let end = start + text.len();
            let clip = |offset: usize| offset.clamp(start, end) - start;
            let marked = clip(marked.start)..clip(marked.end);
            let shape = shape(text.to_owned().into(), Some(marked), window);
            let line = TextLine { start, shape };
            start = end + 1;
            line
        });
        lines.collect()
    }

    fn paint_selection(&self, layout: &Layout, window: &mut Window, cx: &App) {
        let text = &self.field.read(cx).text;
        let selection = text.selection();
        if selection.is_empty() {
            let cursor = layout.position(text.cursor());
            let cursor = Bounds::new(cursor, size(CURSOR_WIDTH, layout.line_height));
            window.paint_quad(fill(cursor, theme::accent()));
        } else {
            for selected in layout.select(&selection) {
                window.paint_quad(fill(selected, theme::selection()));
            }
        }
    }
}

fn shape(
    text: SharedString,
    marked: Option<std::ops::Range<usize>>,
    window: &mut Window,
) -> ShapedLine {
    let style = window.text_style();
    let color = if marked.is_some() {
        style.color
    } else {
        theme::line_number().into()
    };
    let marked = marked.unwrap_or(0..0);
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

impl Element for TextArea {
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
        let rows = self.field.read(cx).content().split('\n').count();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = (window.line_height() * rows.min(MAX_ROWS) as f32).into();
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
        Some(self.lay_out(bounds, window, cx))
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
            let height = layout.line_height;
            for line in &layout.lines {
                let origin = point(
                    bounds.left() - layout.scroll.x,
                    layout.position(line.start).y,
                );
                line.shape
                    .paint(origin, height, TextAlign::Left, None, window, cx)
                    .ok();
            }
        });
        self.field
            .update(cx, |field, _| field.layout = Some(layout));
    }
}
