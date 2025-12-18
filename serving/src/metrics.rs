use std::time::Instant;

pub struct Metrics {
    pub request_count: u64,
    pub error_count: u64,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            request_count: 0,
            error_count: 0,
        }
    }
}

pub struct RequestTimer {
    start: Instant,
}

impl RequestTimer {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    pub fn elapsed_ms(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }
}
