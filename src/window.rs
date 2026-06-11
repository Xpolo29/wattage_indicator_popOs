use std::process::Command as execv;

use cosmic::{
    app,
    applet::cosmic_panel_config::PanelAnchor,
    cctk::sctk::reexports::calloop,
    iced::{
        subscription,
        wayland::popup::{destroy_popup, get_popup},
        widget::{column, row, text, vertical_space},
        window, Alignment, Length, Rectangle, Subscription,
        time,
    },
    iced_core::alignment::{Horizontal, Vertical},
    iced_style::application,
    iced_widget::{horizontal_rule, Column},
    widget::{
        button, container, divider, grid, horizontal_space, icon, rectangle_tracker::*, Button,
        Grid, Space,
    },
    Command, Element, Theme,
};

pub struct Window {
    core: cosmic::app::Core,
    popup: Option<window::Id>,
    rectangle_tracker: Option<RectangleTracker<u32>>,
    rectangle: Rectangle,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
}

impl Window {

}

impl cosmic::Application for Window {
    type Message = Message;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &'static str = "applet_test";

    fn init(
        core: app::Core,
        _flags: Self::Flags,
    ) -> (Self, cosmic::iced::Command<app::Message<Self::Message>>) {
        
        (
            Self {
                core,
                popup: None,
                rectangle_tracker: None,
                rectangle: Rectangle::default(),
            },
            Command::none(),
        )
    }

    fn core(&self) -> &cosmic::app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::app::Core {
        &mut self.core
    }

    fn style(&self) -> Option<<Theme as application::StyleSheet>::Style> {
        Some(cosmic::applet::style())
    }

    fn update(
        &mut self,
        message: Self::Message,
    ) -> cosmic::iced::Command<app::Message<Self::Message>> {
        match message {
            Message::Tick => {
                self.view();
                Command::none()
            }
            
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(std::time::Duration::from_secs(5)).map(|_|Message::Tick)
    }

    fn view(&self) -> Element<Message> {
        let horizontal = matches!(
            self.core.applet.anchor,
            PanelAnchor::Top | PanelAnchor::Bottom
        );

        let output = execv::new("cat")
        .arg("/sys/class/power_supply/BAT0/power_now")
        .output();

        let text : String;

        match output {
            Ok(v) => {
                let mut value : f32 = String::from_utf8(v.stdout).unwrap().trim().parse().unwrap();
                value = value / 1000000.0;
                text = format!("{:.2} W", value);
            },
            Err(e) => text = String::from("-INF W")
        }

        let output = execv::new("cat")
        .arg("/sys/class/power_supply/BAT0/capacity")
        .output();

        let text2 : String;

        match output {
            Ok(v) => {
                let mut value : f32 = String::from_utf8(v.stdout).unwrap().trim().parse().unwrap();
                text2 = format!("{} %", value);
            },
            Err(e) => text2 = String::from("INF %")
        }


        let button = cosmic::widget::button(
                Element::from(
                row!(

                    self.core.applet.text(format!("{} ({})", text2, text)),
                    container(vertical_space(Length::Fixed(
                        (self.core.applet.suggested_size(true).1
                            + 2 * self.core.applet.suggested_padding(true))
                            as f32
                    )))
                )
                .align_items(Alignment::Center),
            )
        )
        .padding(
            [0, self.core.applet.suggested_padding(true)]
        )
        .style(cosmic::theme::Button::AppletIcon);

        if let Some(tracker) = self.rectangle_tracker.as_ref() {
            tracker.container(0, button).ignore_bounds(true).into()
        } else {
            button.into()
        }
    }
}

