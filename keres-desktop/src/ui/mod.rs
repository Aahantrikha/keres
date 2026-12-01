mod pages;
mod widgets;

use crate::app::{App, Message, Page};
use crate::theme;
use crate::ui::widgets::{btn_tiny, short_cwd};
use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::Length::Fill;
use iced::{Element, Length};

impl App {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        theme::set_zoom(self.zoom);

        let content = match self.page {
            Page::Vaults => self.page_vaults(),
            Page::Files => self.page_files(),
            Page::Passwords => self.page_passwords(),
            Page::Security => self.page_security(),
        };

        row![
            self.sidebar(),
            container(self.status_area(content))
                .width(Fill)
                .height(Fill)
                .padding([20, 24]),
        ]
        .into()
    }

    fn sidebar(&self) -> Element<'_, Message> {
        let status = match self.notice.last() {
            Some((true, msg)) => text(format!("» {msg}"))
                .size(theme::sz(10.0))
                .color(theme::GREEN),
            Some((false, msg)) => text(format!("» {msg}"))
                .size(theme::sz(10.0))
                .color(theme::RED),
            None if crate::util::using_legacy_dir() => text("» legacy ~/.krypton data dir")
                .size(theme::sz(10.0))
                .color(theme::ACCENT),
            None => text(short_cwd()).size(theme::sz(10.0)).color(theme::FAINT),
        };

        let zoom = column![
            text("ZOOM").size(theme::sz(10.0)).color(theme::FAINT),
            row![
                btn_tiny("−", Message::ZoomOut),
                text(format!("{}%", self.zoom))
                    .size(theme::sz(11.0))
                    .color(theme::DIM),
                btn_tiny("+", Message::ZoomIn),
                btn_tiny("reset", Message::ZoomReset),
            ]
            .spacing(4)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(6);

        container(
            column![
                text("KERES")
                    .size(theme::sz(20.0))
                    .color(theme::ACCENT)
                    .font(iced::Font {
                        weight: iced::font::Weight::Bold,
                        ..theme::MONO
                    }),
                text("encrypted vaults · local first")
                    .size(theme::sz(10.0))
                    .color(theme::FAINT),
                Space::new().height(Length::Fixed(18.0)),
                self.nav_tab(Page::Vaults, "vault"),
                self.nav_tab(Page::Passwords, "passwords"),
                self.nav_tab(Page::Files, "containers"),
                self.nav_tab(Page::Security, "security"),
                Space::new().height(Fill),
                zoom,
                Space::new().height(Length::Fixed(12.0)),
                status,
            ]
            .spacing(6)
            .padding(16),
        )
        .width(Length::Fixed(
            (210.0 * theme::zoom_percent() as f32 / 100.0).clamp(210.0, 360.0),
        ))
        .height(Fill)
        .style(theme::sidebar)
        .into()
    }

    fn nav_tab(&self, page: Page, label: &'static str) -> Element<'_, Message> {
        let active = self.page == page;
        let color = if active { theme::ACCENT } else { theme::DIM };
        button(text(label).size(theme::sz(13.0)).color(color))
            .padding([10, 14])
            .width(Fill)
            .style(move |theme, status| theme::nav(active)(theme, status))
            .on_press(Message::Nav(page))
            .into()
    }

    fn status_area<'a>(&'a self, content: Element<'a, Message>) -> Element<'a, Message> {
        container(
            scrollable(content)
                .id(self.scroll_id.clone())
                .style(theme::scrollable_style)
                .width(Fill)
                .height(Fill),
        )
        .width(Fill)
        .height(Fill)
        .into()
    }
}
