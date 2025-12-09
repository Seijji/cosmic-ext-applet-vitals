use crate::sensors::sys_thermal_zone_reader::ThermalZoneStatus;
use crate::sensors::sensor_traits::SensorReader;
use std::collections::VecDeque;
use log::info;
use crate::configuration::app_configuration::AppConfiguration;

#[derive(Default, Clone, Debug)]
pub struct ThermalStats {
    pub temperature_celsius: f64,
}

impl ThermalStats {
    pub fn new(temperature_celsius: f64) -> Self {
        Self { temperature_celsius }
    }
}

pub struct ThermalMonitor<S: SensorReader<Output = ThermalZoneStatus>> {
    sensor_reader: S,
    sample_buffer: VecDeque<f64>,
    max_samples: usize,
}

impl<S: SensorReader<Output = ThermalZoneStatus>> ThermalMonitor<S> {
    pub fn new(sensor_reader: S, configuration: &AppConfiguration) -> Self {
        info!("Creating new thermal monitor {:?}", configuration.thermal);
        Self {
            sensor_reader,
            sample_buffer: VecDeque::with_capacity(configuration.thermal.max_samples),
            max_samples: configuration.thermal.max_samples
        }
    }

    pub fn poll(&mut self) -> Result<ThermalStats, String> {
        let current = match self.sensor_reader.read() {
            Ok(thermal_status) => thermal_status,
            Err(err) => return Err(err),
        };

        self.sample_buffer.push_back(current.temperature_celsius);

        if self.sample_buffer.len() > self.max_samples {
            self.sample_buffer.pop_front();
        }

        let average_temperature = self.sample_buffer.iter().sum::<f64>() / self.sample_buffer.len() as f64;

        Ok(ThermalStats::new(average_temperature))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct MockThermalReader {
        readings: Vec<Result<ThermalZoneStatus, String>>,
        index: Cell<usize>,
    }

    impl MockThermalReader {
        fn new(readings: Vec<Result<ThermalZoneStatus, String>>) -> Self {
            Self {
                readings,
                index: Cell::new(0),
            }
        }
    }

    impl SensorReader for MockThermalReader {
        type Output = ThermalZoneStatus;

        fn read(&self) -> Result<Self::Output, String> {
            let read_index = self.index.get();
            let reading = self.readings[read_index].clone();

            self.index.set(read_index + 1);
            reading
        }
    }

    fn make_config(max_samples: usize) -> AppConfiguration {
        let mut cfg = AppConfiguration::default();
        cfg.thermal.max_samples = max_samples;
        cfg
    }

    #[test]
    fn single_poll_returns_temperature() {
        let reader = MockThermalReader::new(vec![Ok(ThermalZoneStatus::new(45.5))]);
        let mut monitor = ThermalMonitor::new(reader, &make_config(4));

        let stats = monitor.poll().expect("poll should succeed");

        assert!((stats.temperature_celsius - 45.5).abs() < 0.001);
    }

    #[test]
    fn multiple_polls_average_temperature() {
        let reader = MockThermalReader::new(vec![
            Ok(ThermalZoneStatus::new(40.0)),
            Ok(ThermalZoneStatus::new(50.0)),
        ]);
        let mut monitor = ThermalMonitor::new(reader, &make_config(4));

        let reading1 = monitor.poll().unwrap();
        assert!((reading1.temperature_celsius - 40.0).abs() < 0.001);

        let reading2 = monitor.poll().unwrap();
        assert!((reading2.temperature_celsius - 45.0).abs() < 0.001);
    }

    #[test]
    fn sample_buffer_trims_to_max_samples() {
        let reader = MockThermalReader::new(vec![
            Ok(ThermalZoneStatus::new(40.0)),
            Ok(ThermalZoneStatus::new(45.0)),
            Ok(ThermalZoneStatus::new(50.0)),
        ]);
        let mut monitor = ThermalMonitor::new(reader, &make_config(2));

        _ = monitor.poll();
        _ = monitor.poll();
        _ = monitor.poll();

        assert!(monitor.sample_buffer.len() == 2);
    }

    #[test]
    fn error_is_propagated() {
        let reader = MockThermalReader::new(vec![Err("sensor error".to_string())]);
        let mut monitor = ThermalMonitor::new(reader, &make_config(1));

        let err = monitor.poll().unwrap_err();
        assert_eq!(err, "sensor error");
    }
}
