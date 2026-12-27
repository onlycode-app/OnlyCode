mod items;

use gpui::{Context, Div, MouseButton, OwnedMenu, Pixels, Window, deferred, div, prelude::*, px};

use crate::theme;

pub const HEIGHT: Pixels = px(30.);

#[derive(Default)]
pub struct MenuBar {
    open: Option<usize>,
    submenu: Option<String>,
}

impl MenuBar {
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.show(None, cx);
    }

    fn show(&mut self, menu: Option<usize>, cx: &mut Context<Self>) {
        self.open = menu;
        self.submenu = None;
        cx.notify();
    }

    fn render_menu(
        &self,
        index: usize,
        menu: OwnedMenu,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_open = self.open == Some(index);
        let name = menu.name.clone();
        let title = div()
            .debug_selector(|| format!("menu-bar-{name}"))
            .px(px(10.))
            .py(px(3.))
            .rounded_md()
            .when(is_open, |title| title.bg(theme::hover()))
            .hover(|style| style.bg(theme::hover()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |bar, _, _, cx| bar.show((!is_open).then_some(index), cx)),
            )
            .on_mouse_move(cx.listener(move |bar, _, _, cx| {
                if bar.open.is_some_and(|open| open != index) {
                    bar.show(Some(index), cx);
                }
            }))
            .child(menu.name);
        let items = is_open.then(|| {
            let list = self.render_items(menu.items, false, window, cx);
            deferred(list.top_full().left_0()).with_priority(2)
        });
        div().relative().child(title).children(items)
    }

    fn render_backdrop(window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let backdrop = div()
            .absolute()
            .top(HEIGHT)
            .left_0()
            .w(window.viewport_size().width)
            .h(window.viewport_size().height)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|bar, _, _, cx| bar.close(cx)),
            );
        deferred(backdrop).with_priority(1)
    }
}

impl Render for MenuBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menus = cx.get_menus().unwrap_or_default().into_iter().enumerate();
        let menus: Vec<_> = menus
            .map(|(index, menu)| self.render_menu(index, menu, window, cx))
            .collect();
        let backdrop = self
            .open
            .is_some()
            .then(|| Self::render_backdrop(window, cx));
        div()
            .debug_selector(|| "menu-bar".into())
            .relative()
            .flex_none()
            .w_full()
            .h(HEIGHT)
            .px_2()
            .flex()
            .items_center()
            .children(menus)
            .children(backdrop)
    }
}
