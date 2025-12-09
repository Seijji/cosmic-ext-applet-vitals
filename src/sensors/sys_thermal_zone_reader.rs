use std::fs;
use std::path::Path;
use crate::sensors::sensor_traits::SensorReader;

const HWMON_BASE: &str = "/sys/class/hwmon";
const THERMAL_ZONE_BASE: &str = "/sys/class/thermal";
const THERMAL_TYPE_CPU: &str = "x86_pkg_temp";

#[derive(Default, Clone)]
pub struct ThermalZoneStatus {
    pub temperature_celsius: f64,
}

impl ThermalZoneStatus {
    pub fn new(temperature_celsius: f64) -> Self {
        ThermalZoneStatus { temperature_celsius }
    }
}

#[derive(Default)]
pub struct SysThermalZoneSensorReader;

impl SensorReader for SysThermalZoneSensorReader {
    type Output = ThermalZoneStatus;

    fn read(&self) -> Result<ThermalZoneStatus, String> {
        // Try hwmon first (works for AMD k10temp, Intel coretemp, etc.)
        if let Ok(temp) = self.read_hwmon() {
            return Ok(temp);
        }

        // Fall back to thermal zones (Intel x86_pkg_temp)
        self.read_thermal_zones()
    }
}

impl SysThermalZoneSensorReader {
    /// Read CPU temperature from hwmon devices (AMD k10temp, Intel coretemp, etc.)
    fn read_hwmon(&self) -> Result<ThermalZoneStatus, String> {
        let hwmon_base = Path::new(HWMON_BASE);

        if !hwmon_base.exists() {
            return Err("hwmon directory not found".to_string());
        }

        let entries = fs::read_dir(hwmon_base)
            .map_err(|e| format!("Unable to read hwmon directory: {}", e))?;

        let mut temperatures = Vec::new();

        for entry in entries.flatten() {
            let path = entry.path();

            // Read the name file to identify CPU sensors
            let name_path = path.join("name");
            if let Ok(name) = fs::read_to_string(&name_path) {
                let name = name.trim();

                // Look for CPU temperature sensors
                // k10temp = AMD Ryzen/EPYC, coretemp = Intel, zenpower = AMD alternative
                if name == "k10temp" || name == "coretemp" || name == "zenpower" {
                    // Read all temperature inputs (temp1_input, temp2_input, etc.)
                    if let Ok(temp_entries) = fs::read_dir(&path) {
                        for temp_entry in temp_entries.flatten() {
                            let temp_file = temp_entry.file_name();
                            let temp_file_str = temp_file.to_string_lossy();

                            // Only read temp*_input files
                            if temp_file_str.starts_with("temp") && temp_file_str.ends_with("_input") {
                                if let Ok(temp_str) = fs::read_to_string(temp_entry.path()) {
                                    if let Ok(temp_millidegrees) = temp_str.trim().parse::<i64>() {
                                        // Convert from millidegrees to degrees Celsius
                                        temperatures.push(temp_millidegrees as f64 / 1000.0);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if temperatures.is_empty() {
            return Err("No CPU hwmon sensors found".to_string());
        }

        // Return the maximum temperature (hottest reading)
        let max_temp = temperatures.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        Ok(ThermalZoneStatus::new(max_temp))
    }

    /// Read CPU temperature from thermal zones (Intel x86_pkg_temp)
    fn read_thermal_zones(&self) -> Result<ThermalZoneStatus, String> {
        let thermal_base = Path::new(THERMAL_ZONE_BASE);

        if !thermal_base.exists() {
            return Err(format!("Thermal zone directory not found: {}", THERMAL_ZONE_BASE));
        }

        let entries = fs::read_dir(thermal_base)
            .map_err(|e| format!("Unable to read thermal zone directory: {}", e))?;

        let mut temperatures = Vec::new();

        for entry in entries.flatten() {
            let path = entry.path();
            let zone_name = match path.file_name() {
                Some(name) => name.to_string_lossy().to_string(),
                None => continue,
            };

            // Only process thermal_zone directories
            if !zone_name.starts_with("thermal_zone") {
                continue;
            }

            // Check the type file to see if this is a CPU sensor
            let type_path = path.join("type");
            if let Ok(thermal_type) = fs::read_to_string(&type_path) {
                let thermal_type = thermal_type.trim();

                // Look for CPU-related thermal zones
                if thermal_type == THERMAL_TYPE_CPU || thermal_type.contains("cpu") || thermal_type.contains("CPU") {
                    let temp_path = path.join("temp");
                    if let Ok(temp_str) = fs::read_to_string(&temp_path) {
                        if let Ok(temp_millidegrees) = temp_str.trim().parse::<i64>() {
                            // Convert from millidegrees to degrees Celsius
                            temperatures.push(temp_millidegrees as f64 / 1000.0);
                        }
                    }
                }
            }
        }

        if temperatures.is_empty() {
            return Err("No CPU thermal zones found".to_string());
        }

        // Return the maximum temperature (hottest core)
        let max_temp = temperatures.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        Ok(ThermalZoneStatus::new(max_temp))
    }
}
