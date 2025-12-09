use crate::app::{AppState, Message};
use crate::configuration::app_configuration::AppConfiguration;
use crate::monitors::thermal_monitor::ThermalStats;
use crate::ui::components::indicator::{indicator, IndicatorProps, IndicatorValueItem};
use cosmic::iced::Color;
use cosmic::Element;

impl ThermalStats {

    pub fn draw<'app>(&self, app_state: &'app AppState, horizontal: bool) -> Option<Element<'app, Message>> {
        let core = app_state.core();
        let configuration = app_state.configuration();

        if self.is_hidden(configuration) {
            return None;
        }

        let text = if configuration.thermal.hide_label { None } else { configuration.thermal.label_text.clone() };

        let display_item_color = self.label_colour(app_state);
        let font_size = app_state.font_size(horizontal);

        let max_text_width = if configuration.general.fix_indicator_size {
            app_state
                .app_text_measurements()
                .measure(self.max_label_text(), font_size)
        } else {
            None
        };

        let values = vec![IndicatorValueItem {
            text: self.value(app_state.configuration()),
            icon: None,
        }];

        indicator(
            core,
            IndicatorProps {
                label_text: text,
                label_colour: display_item_color,
                font_size,
                font: app_state.active_interface_font(),
                value_width: max_text_width,
                horizontal,
                spacing: app_state.core().applet.suggested_padding(true),
                icon_spacing: 2,
                values,
            },
        )
    }

    fn label_colour(&self, app_state: &AppState) -> Color {
        app_state
            .configuration()
            .thermal
            .label_colour
            .as_deref()
            .and_then(|key| app_state.app_colours().get(key))
            .map_or(Color::WHITE, |c| Color::new(c.red, c.green, c.blue, c.alpha))
    }

    fn value(&self, _app_config: &AppConfiguration) -> String {
        format!("{:.1}°C", self.temperature_celsius)
    }

    fn max_label_text(&self) -> &'static str {
        "99.9°C"
    }

    fn is_hidden(&self, app_config: &AppConfiguration) -> bool {
        app_config.thermal.hide_indicator
    }
}
