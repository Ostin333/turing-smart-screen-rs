// SPDX-License-Identifier: GPL-3.0-or-later

pub trait CustomSensor: Send {
    fn as_numeric(&mut self) -> Option<f64>;

    fn as_string(&mut self) -> Option<String>;

    fn last_values(&self) -> Option<Vec<f64>>;
}

pub type CustomSensorFactory = fn() -> Box<dyn CustomSensor>;

pub const CUSTOM_SENSORS: &[(&str, CustomSensorFactory)] = &[
    ("ExampleCustomNumericData", || Box::new(ExampleCustomNumericData::default())),
    ("ExampleCustomTextOnlyData", || Box::new(ExampleCustomTextOnlyData)),
];

pub fn create_custom_sensor(name: &str) -> Option<Box<dyn CustomSensor>> {
    CUSTOM_SENSORS.iter().find(|(registered, _)| *registered == name).map(|(_, factory)| factory())
}

pub struct ExampleCustomNumericData {
    value: f64,
    history: Vec<f64>,
}

impl Default for ExampleCustomNumericData {
    fn default() -> Self {
        Self { value: f64::NAN, history: vec![f64::NAN; 10] }
    }
}

impl CustomSensor for ExampleCustomNumericData {
    fn as_numeric(&mut self) -> Option<f64> {
        self.value = 75.845;
        self.history.push(self.value);
        self.history.remove(0);
        Some(self.value)
    }

    fn as_string(&mut self) -> Option<String> {
        Some(format!("{:>5.1}%", self.value))
    }

    fn last_values(&self) -> Option<Vec<f64>> {
        Some(self.history.clone())
    }
}

pub struct ExampleCustomTextOnlyData;

impl CustomSensor for ExampleCustomTextOnlyData {
    fn as_numeric(&mut self) -> Option<f64> {
        None
    }

    fn as_string(&mut self) -> Option<String> {
        Some(format!("Rust: {}", env!("CARGO_PKG_VERSION")))
    }

    fn last_values(&self) -> Option<Vec<f64>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_example_matches_python_output() {
        let mut sensor = create_custom_sensor("ExampleCustomNumericData").unwrap();
        assert_eq!(sensor.as_numeric(), Some(75.845));
        assert_eq!(sensor.as_string().as_deref(), Some(" 75.8%"));
        let values = sensor.last_values().unwrap();
        assert_eq!(values.len(), 10);
        assert_eq!(values[9], 75.845);
        assert!(values[0].is_nan());
    }

    #[test]
    fn unknown_sensor_is_not_registered() {
        assert!(create_custom_sensor("Missing").is_none());
    }
}
