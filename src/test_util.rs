//! Shared mocks for unit tests.

use core::future::Future;
use core::task::{Context, Poll, Waker};
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::{ErrorKind, ErrorType, I2c, Operation};

pub fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = core::pin::pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

/// Delay that records the total time requested.
#[derive(Default)]
pub struct RecDelay {
    total_ns: u64,
}

impl RecDelay {
    pub fn total_ms(&self) -> u64 {
        self.total_ns / 1_000_000
    }
}

impl DelayNs for RecDelay {
    async fn delay_ns(&mut self, ns: u32) {
        self.total_ns += ns as u64;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusError;

impl embedded_hal_async::i2c::Error for BusError {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Other
    }
}

/// Scripted I²C mock: reads return the queued frames in order (the last one
/// repeats), writes are recorded.
pub struct MockI2c {
    frames: Vec<[u8; 6]>,
    next: usize,
    ops: usize,
    fail_on_op: Option<usize>,
    pub writes: Vec<Vec<u8>>,
}

impl MockI2c {
    pub fn new(frames: &[[u8; 6]]) -> Self {
        Self {
            frames: frames.to_vec(),
            next: 0,
            ops: 0,
            fail_on_op: None,
            writes: Vec::new(),
        }
    }

    /// Makes the n-th bus operation (1-based) fail.
    pub fn fail_on_op(mut self, n: usize) -> Self {
        self.fail_on_op = Some(n);
        self
    }
}

impl ErrorType for MockI2c {
    type Error = BusError;
}

impl I2c for MockI2c {
    async fn transaction(
        &mut self,
        _address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        for op in operations {
            self.ops += 1;
            if self.fail_on_op == Some(self.ops) {
                return Err(BusError);
            }
            match op {
                Operation::Write(data) => self.writes.push(data.to_vec()),
                Operation::Read(buf) => {
                    let idx = self.next.min(self.frames.len() - 1);
                    self.next += 1;
                    let n = buf.len();
                    buf.copy_from_slice(&self.frames[idx][..n]);
                }
            }
        }
        Ok(())
    }
}
