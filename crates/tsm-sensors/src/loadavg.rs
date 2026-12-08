// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(windows)]
mod imp {
    use std::sync::{Arc, Mutex, Weak};
    use std::thread;
    use std::time::Duration;

    use windows::Win32::System::Performance::{
        PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PdhAddEnglishCounterW,
        PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterValue, PdhOpenQueryW,
    };
    use windows::core::w;

    const SAMPLE_PERIOD_SECONDS: f64 = 5.0;
    const PDH_SUCCESS: u32 = 0;

    type Averages = Arc<Mutex<(f64, f64, f64)>>;

    pub struct LoadAverage {
        averages: Averages,
        started: std::sync::Once,
    }

    impl LoadAverage {
        pub fn new() -> Self {
            Self {
                averages: Arc::new(Mutex::new((0.0, 0.0, 0.0))),
                started: std::sync::Once::new(),
            }
        }

        pub fn get(&self) -> (f64, f64, f64) {
            self.started.call_once(|| {
                let weak = Arc::downgrade(&self.averages);
                thread::Builder::new()
                    .name("load-average".into())
                    .spawn(move || sample_forever(weak))
                    .ok();
            });
            *self.averages.lock().unwrap_or_else(|e| e.into_inner())
        }
    }

    fn queue_length(query: PDH_HQUERY, counter: PDH_HCOUNTER) -> Option<f64> {
        let mut value = PDH_FMT_COUNTERVALUE::default();
        unsafe {
            if PdhCollectQueryData(query) != PDH_SUCCESS {
                return None;
            }
            if PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut value) != PDH_SUCCESS
            {
                return None;
            }
            Some(value.Anonymous.doubleValue)
        }
    }

    fn sample_forever(averages: Weak<Mutex<(f64, f64, f64)>>) {
        let mut query = PDH_HQUERY::default();
        let mut counter = PDH_HCOUNTER::default();
        unsafe {
            if PdhOpenQueryW(None, 0, &mut query) != PDH_SUCCESS {
                return;
            }
            if PdhAddEnglishCounterW(
                query,
                w!("\\System\\Processor Queue Length"),
                0,
                &mut counter,
            ) != PDH_SUCCESS
            {
                PdhCloseQuery(query);
                return;
            }
        }
        let factors = [60.0, 300.0, 900.0].map(|window| (-SAMPLE_PERIOD_SECONDS / window).exp());
        loop {
            thread::sleep(Duration::from_secs_f64(SAMPLE_PERIOD_SECONDS));
            let Some(shared) = averages.upgrade() else {
                break;
            };
            if let Some(load) = queue_length(query, counter) {
                let mut current = shared.lock().unwrap_or_else(|e| e.into_inner());
                current.0 = current.0 * factors[0] + load * (1.0 - factors[0]);
                current.1 = current.1 * factors[1] + load * (1.0 - factors[1]);
                current.2 = current.2 * factors[2] + load * (1.0 - factors[2]);
            }
        }
        unsafe {
            PdhCloseQuery(query);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use sysinfo::System;

    pub struct LoadAverage;

    impl LoadAverage {
        pub fn new() -> Self {
            Self
        }

        pub fn get(&self) -> (f64, f64, f64) {
            match System::load_average() {
                Ok(load) => (load.one, load.five, load.fifteen),
                Err(_) => (f64::NAN, f64::NAN, f64::NAN),
            }
        }
    }
}

pub use imp::LoadAverage;
