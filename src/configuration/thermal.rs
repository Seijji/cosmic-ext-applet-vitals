use crate::configuration::app_configuration::{
    THERMAL_SETTINGS_WINDOW_ID, HIDE_INDICATOR_SETTING_KEY, HIDE_LABEL_SETTING_KEY, LABEL_COLOUR_SETTING_KEY, LABEL_TEXT_SETTING_KEY,
    MAX_SAMPLES_SETTING_KEY, UPDATE_INTERVAL_SETTING_KEY,
};
use crate::configuration::validation::ConfigurationValidation;
use crate::core::app_colours::ACCENT_RED;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use crate::core::settings::SettingsForm;

/// The configuration for the Thermal monitor
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct ThermalConfiguration {
    /// Whether to hide the thermal indicator from the panel
    pub hide_indicator: bool,
    /// Whether to hide only the label for this indicator
    pub hide_label: bool,
    /// The duration between each update interval, i.e. 5 seconds
    pub update_interval: Duration,
    /// The number of samples to keep and average for the final result
    pub max_samples: usize,
    /// The indicator icon colour key
    pub label_colour: Option<String>,
    /// The indicator label text
    pub label_text: Option<String>,
}

impl Default for ThermalConfiguration {
    fn default() -> Self {
        ThermalConfiguration {
            update_interval: Duration::from_secs(2),
            max_samples: 4,
            hide_indicator: false,
            hide_label: false,
            label_colour: Some(ACCENT_RED.to_string()),
            label_text: Some("TEMP".to_string()),
        }
    }
}

impl ThermalConfiguration {
    pub fn update(&self, settings_form: &SettingsForm) -> Self {
        if settings_form.settings_window_id != THERMAL_SETTINGS_WINDOW_ID.clone() {
            panic!("Attempted to update thermal settings from a non-thermal settings window.")
        }

        ThermalConfiguration {
            hide_indicator: ConfigurationValidation::sanitise_boolean_input(
                settings_form
                    .values
                    .get(HIDE_INDICATOR_SETTING_KEY)
                    .expect("Hide indicator missing from settings form options")
                    .value
                    .clone(),
                self.hide_indicator,
            ),
            hide_label: ConfigurationValidation::sanitise_boolean_input(
                settings_form
                    .values
                    .get(HIDE_LABEL_SETTING_KEY)
                    .expect("Hide label missing from settings form options")
                    .value
                    .clone(),
                self.hide_label,
            ),
            update_interval: ConfigurationValidation::sanitise_interval_input(
                settings_form
                    .values
                    .get(UPDATE_INTERVAL_SETTING_KEY)
                    .expect("Update interval missing from settings form options")
                    .value
                    .clone(),
                self.update_interval,
            ),
            max_samples: ConfigurationValidation::sanitise_max_samples(
                settings_form
                    .values
                    .get(MAX_SAMPLES_SETTING_KEY)
                    .expect("Max samples missing from settings form options")
                    .value
                    .clone(),
                self.max_samples,
            ),
            label_colour: Some(
                settings_form
                    .values
                    .get(LABEL_COLOUR_SETTING_KEY)
                    .expect("Label colour setting missing from settings form options")
                    .value
                    .clone(),
            ),
            label_text: Some(ConfigurationValidation::sanitise_label_text(
                settings_form
                    .values
                    .get(LABEL_TEXT_SETTING_KEY)
                    .expect("Label text missing from settings form options")
                    .value
                    .clone(),
                self.label_text.clone().unwrap_or_default(),),
            ),
        }
    }
}
