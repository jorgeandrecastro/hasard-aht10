//! Timing and polling configuration.

/// Timing and polling parameters of the driver.
///
/// The defaults follow the AHT10 datasheet (≥ 40 ms power-up, ~75 ms
/// conversion) with a small safety margin. Tune them only if your board or
/// a clone needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    /// Wait after power-up before the first command, in ms.
    pub power_up_delay_ms: u32,
    /// Wait after a soft reset, in ms.
    pub reset_delay_ms: u32,
    /// Wait after the initialisation command, in ms.
    pub init_delay_ms: u32,
    /// Wait after triggering a measurement, before the first poll, in ms.
    pub measure_delay_ms: u32,
    /// Delay between two busy polls, in ms.
    pub poll_interval_ms: u32,
    /// Maximum number of reads while the sensor reports busy
    /// (`0` is treated as `1`).
    pub max_polls: u8,
}

impl Config {
    /// Datasheet-based defaults.
    pub const DEFAULT: Self = Self {
        power_up_delay_ms: 40,
        reset_delay_ms: 20,
        init_delay_ms: 10,
        measure_delay_ms: 80,
        poll_interval_ms: 10,
        max_polls: 10,
    };

    /// Returns a copy with another busy-poll limit.
    pub const fn with_max_polls(mut self, max_polls: u8) -> Self {
        self.max_polls = max_polls;
        self
    }

    /// Returns a copy with another conversion wait.
    pub const fn with_measure_delay_ms(mut self, ms: u32) -> Self {
        self.measure_delay_ms = ms;
        self
    }

    /// Returns a copy with another busy-poll interval.
    pub const fn with_poll_interval_ms(mut self, ms: u32) -> Self {
        self.poll_interval_ms = ms;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::DEFAULT
    }
}
