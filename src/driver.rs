//! I²C driver: initialisation, recovery and measurement.

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c;

use crate::command::{self, DEFAULT_ADDRESS, FRAME_LEN};
use crate::config::Config;
use crate::error::Error;
use crate::measurement::Measurement;
use crate::status::Status;

/// Async AHT10 driver.
///
/// Generic over an [`I2c`] bus and a [`DelayNs`] provider. With a time
/// backend feature enabled, [`Aht10::new_with_timer`] needs no delay argument.
#[derive(Debug)]
pub struct Aht10<I2C, D> {
    i2c: I2C,
    delay: D,
    address: u8,
    config: Config,
}

#[cfg(any(feature = "time-riscv", feature = "time-arm"))]
impl<I2C: I2c> Aht10<I2C, crate::delay::TimerDelay> {
    /// Creates a driver that waits with the selected time backend
    /// (`hasard-time` or `embassy-time`), at address `0x38`.
    pub fn new_with_timer(i2c: I2C) -> Self {
        Self::new(i2c, crate::delay::TimerDelay)
    }
}

impl<I2C, D> Aht10<I2C, D>
where
    I2C: I2c,
    D: DelayNs,
{
    /// Creates a driver at the default address (`0x38`) with the default
    /// [`Config`]. No bus traffic happens here; call [`init`](Self::init).
    pub fn new(i2c: I2C, delay: D) -> Self {
        Self {
            i2c,
            delay,
            address: DEFAULT_ADDRESS,
            config: Config::DEFAULT,
        }
    }

    /// Uses another I²C address (multiplexers, clones).
    #[must_use]
    pub fn with_address(mut self, address: u8) -> Self {
        self.address = address;
        self
    }

    /// Uses another timing [`Config`].
    #[must_use]
    pub fn with_config(mut self, config: Config) -> Self {
        self.config = config;
        self
    }

    /// Configured I²C address.
    pub fn address(&self) -> u8 {
        self.address
    }

    /// Active timing configuration.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Powers up, resets and calibrates the sensor.
    ///
    /// Returns [`Error::NotCalibrated`] if the calibration flag is not set
    /// afterwards.
    pub async fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        self.delay.delay_ms(self.config.power_up_delay_ms).await;
        self.recover().await
    }

    /// Soft-resets and re-calibrates the sensor, without the power-up wait.
    ///
    /// Use it to get back to a known state after [`Error::Timeout`],
    /// [`Error::NotCalibrated`] or [`Error::InvalidData`].
    pub async fn recover(&mut self) -> Result<(), Error<I2C::Error>> {
        self.soft_reset().await?;
        self.i2c
            .write(self.address, &command::INITIALIZE)
            .await
            .map_err(Error::I2c)?;
        self.delay.delay_ms(self.config.init_delay_ms).await;

        if self.status().await?.is_calibrated() {
            Ok(())
        } else {
            Err(Error::NotCalibrated)
        }
    }

    /// Sends a soft reset and waits for the sensor to restart.
    pub async fn soft_reset(&mut self) -> Result<(), Error<I2C::Error>> {
        self.i2c
            .write(self.address, &[command::SOFT_RESET])
            .await
            .map_err(Error::I2c)?;
        self.delay.delay_ms(self.config.reset_delay_ms).await;
        Ok(())
    }

    /// Reads the status byte.
    pub async fn status(&mut self) -> Result<Status, Error<I2C::Error>> {
        let mut buf = [0u8; 1];
        self.i2c
            .read(self.address, &mut buf)
            .await
            .map_err(Error::I2c)?;
        Ok(Status::from_raw(buf[0]))
    }

    /// Triggers a measurement, waits for completion and returns the result.
    ///
    /// # Errors
    ///
    /// * [`Error::I2c`]: bus failure
    /// * [`Error::Timeout`]: still busy after `max_polls` reads
    /// * [`Error::NotCalibrated`]: the sensor lost its calibration
    /// * [`Error::InvalidData`]: implausible all-zero frame
    pub async fn measure(&mut self) -> Result<Measurement, Error<I2C::Error>> {
        self.i2c
            .write(self.address, &command::TRIGGER_MEASUREMENT)
            .await
            .map_err(Error::I2c)?;
        self.delay.delay_ms(self.config.measure_delay_ms).await;

        let polls = self.config.max_polls.max(1);
        let mut frame = [0u8; FRAME_LEN];
        for attempt in 0..polls {
            self.i2c
                .read(self.address, &mut frame)
                .await
                .map_err(Error::I2c)?;
            let status = Status::from_raw(frame[0]);
            if !status.is_busy() {
                if !status.is_calibrated() {
                    return Err(Error::NotCalibrated);
                }
                return Measurement::from_frame(&frame).ok_or(Error::InvalidData);
            }
            if attempt + 1 < polls {
                self.delay.delay_ms(self.config.poll_interval_ms).await;
            }
        }
        Err(Error::Timeout)
    }

    /// Like [`measure`](Self::measure), but runs [`recover`](Self::recover)
    /// and tries again up to `retries` times on a recoverable error
    /// ([`Error::is_recoverable`]). Bus errors are returned immediately.
    pub async fn measure_with_retry(
        &mut self,
        retries: u8,
    ) -> Result<Measurement, Error<I2C::Error>> {
        let mut left = retries;
        loop {
            match self.measure().await {
                Ok(m) => return Ok(m),
                Err(e) if e.is_recoverable() && left > 0 => {
                    left -= 1;
                    self.recover().await?;
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Convenience: returns `(temperature °C, humidity %RH)`.
    pub async fn read(&mut self) -> Result<(f32, f32), Error<I2C::Error>> {
        let m = self.measure().await?;
        Ok((m.temperature_celsius(), m.humidity_percent()))
    }

    /// Consumes the driver and gives back the I²C bus and the delay.
    pub fn release(self) -> (I2C, D) {
        (self.i2c, self.delay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{BusError, MockI2c, RecDelay, block_on};

    const GOOD: [u8; 6] = [0x1C, 0x80, 0x00, 0x08, 0x00, 0x00];
    const BUSY: [u8; 6] = [0x9C, 0x80, 0x00, 0x08, 0x00, 0x00];
    const CAL: [u8; 6] = [0x08, 0, 0, 0, 0, 0];
    const UNCAL: [u8; 6] = [0x00, 0, 0, 0, 0, 0];

    fn driver(frames: &[[u8; 6]]) -> Aht10<MockI2c, RecDelay> {
        Aht10::new(MockI2c::new(frames), RecDelay::default())
    }

    #[test]
    fn init_sequence_and_timing() {
        let mut s = driver(&[CAL]);
        block_on(s.init()).unwrap();
        let (i2c, d) = s.release();
        assert_eq!(i2c.writes, vec![vec![0xBA], vec![0xE1, 0x08, 0x00]]);
        assert_eq!(d.total_ms(), 40 + 20 + 10);
    }

    #[test]
    fn init_fails_when_not_calibrated() {
        let mut s = driver(&[UNCAL]);
        assert_eq!(block_on(s.init()), Err(Error::NotCalibrated));
    }

    #[test]
    fn measure_ok() {
        let mut s = driver(&[GOOD]);
        let m = block_on(s.measure()).unwrap();
        assert_eq!(m.humidity_milli_percent(), 50_000);
        let (i2c, d) = s.release();
        assert_eq!(i2c.writes, vec![vec![0xAC, 0x33, 0x00]]);
        assert_eq!(d.total_ms(), 80);
    }

    #[test]
    fn measure_polls_while_busy() {
        let mut s = driver(&[BUSY, BUSY, GOOD]);
        assert!(block_on(s.measure()).is_ok());
        let (_, d) = s.release();
        assert_eq!(d.total_ms(), 80 + 10 + 10);
    }

    #[test]
    fn measure_times_out() {
        let mut s = driver(&[BUSY]);
        assert_eq!(block_on(s.measure()), Err(Error::Timeout));
        let (_, d) = s.release();
        // 80 ms conversion + 9 poll intervals (none after the last read).
        assert_eq!(d.total_ms(), 80 + 9 * 10);
    }

    #[test]
    fn custom_config_limits_polls() {
        let mut s = driver(&[BUSY]).with_config(Config::DEFAULT.with_max_polls(2));
        assert_eq!(block_on(s.measure()), Err(Error::Timeout));
        let (_, d) = s.release();
        assert_eq!(d.total_ms(), 80 + 10);
    }

    #[test]
    fn zero_max_polls_still_reads_once() {
        let mut s = driver(&[GOOD]).with_config(Config::DEFAULT.with_max_polls(0));
        assert!(block_on(s.measure()).is_ok());
    }

    #[test]
    fn measure_detects_lost_calibration() {
        let mut s = driver(&[[0x10, 0x80, 0x00, 0x08, 0x00, 0x00]]);
        assert_eq!(block_on(s.measure()), Err(Error::NotCalibrated));
    }

    #[test]
    fn measure_rejects_zero_frame() {
        let mut s = driver(&[[0x18, 0, 0, 0, 0, 0]]);
        assert_eq!(block_on(s.measure()), Err(Error::InvalidData));
    }

    #[test]
    fn bus_error_is_propagated() {
        let mut s = Aht10::new(MockI2c::new(&[GOOD]).fail_on_op(1), RecDelay::default());
        assert_eq!(block_on(s.measure()), Err(Error::I2c(BusError)));
    }

    #[test]
    fn retry_recovers_after_timeout() {
        // 10 busy reads (timeout), recovery status read, then a good frame.
        let mut frames = vec![BUSY; 10];
        frames.push(CAL);
        frames.push(GOOD);
        let mut s = driver(&frames);
        let m = block_on(s.measure_with_retry(1)).unwrap();
        assert_eq!(m.temperature_milli_celsius(), 50_000);
        let (i2c, _) = s.release();
        // trigger, reset, init, trigger
        assert_eq!(i2c.writes.len(), 4);
        assert_eq!(i2c.writes[1], vec![0xBA]);
    }

    #[test]
    fn retry_gives_up() {
        let mut s = driver(&[BUSY]);
        assert_eq!(block_on(s.measure_with_retry(0)), Err(Error::Timeout));
    }

    #[test]
    fn retry_does_not_loop_on_bus_error() {
        let mut s = Aht10::new(MockI2c::new(&[GOOD]).fail_on_op(1), RecDelay::default());
        assert_eq!(block_on(s.measure_with_retry(5)), Err(Error::I2c(BusError)));
        let (i2c, _) = s.release();
        assert!(i2c.writes.is_empty());
    }

    #[test]
    fn custom_address_is_used() {
        let s = driver(&[GOOD]).with_address(0x39);
        assert_eq!(s.address(), 0x39);
    }
}
