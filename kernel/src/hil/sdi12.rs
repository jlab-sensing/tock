// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2025.

use crate::ErrorCode;
use crate::hil::uart::Error;

pub trait Transmit<'a> {
    fn transmit(
        &'a self,
        buffer: &'static mut [u8],
        len: usize,
    ) -> Result<(), (ErrorCode, &'static mut [u8])>;

    fn set_transmit_client(&self, client: &'a dyn TransmitClient);
}

pub trait TransmitClient {
    fn transmitted_buffer(
        &self,
        buffer: &'static mut [u8],
        length: usize,
        status: Result<(), ErrorCode>,
    );
}

pub trait Receive<'a> {
    fn receive(
        &'a self,
        buffer: &'static mut [u8],
        max_len: usize,
    ) -> Result<(), (ErrorCode, &'static mut [u8])>;

    fn set_receive_client(&self, client: &'a dyn ReceiveClient);

    /// Cancel an outstanding receive, e.g. because the sensor never answered.
    ///
    /// Returns `Ok(())` if there was nothing to abort, in which case no
    /// callback is generated. Returns `Err(BUSY)` if the abort was started, and
    /// the buffer is then handed back through
    /// [`ReceiveClient::receive_buffer`] with `Err(CANCEL)`. `Err(FAIL)` means
    /// the receive could not be cancelled and the callback arrives when it
    /// finishes on its own.
    fn receive_abort(&self) -> Result<(), ErrorCode>;
}

pub trait ReceiveClient {
    fn receive_buffer(
        &self,
        buffer: &'static mut [u8],
        length: usize,
        status: Result<(), ErrorCode>,
        error: Error,
    );
}
