// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{Read, Write};
use std::thread::sleep;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serialport::{SerialPort, SerialPortInfo, SerialPortType, UsbPortInfo};

pub const OPEN_ATTEMPTS: u32 = 10;
pub const OPEN_RETRY_DELAY: Duration = Duration::from_secs(1);

pub type PortDetector = fn(&[SerialPortInfo]) -> Option<String>;

pub struct SerialLink {
    configured_port: String,
    detector: PortDetector,
    baud_rate: u32,
    rts_cts: bool,
    timeout: Duration,
    port: Option<Box<dyn SerialPort>>,
}

impl SerialLink {
    pub fn new(configured_port: &str, detector: PortDetector, baud_rate: u32) -> Self {
        Self {
            configured_port: configured_port.to_owned(),
            detector,
            baud_rate,
            rts_cts: true,
            timeout: Duration::from_secs(1),
            port: None,
        }
    }

    pub fn with_rts_cts(mut self, rts_cts: bool) -> Self {
        self.rts_cts = rts_cts;
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn is_auto(&self) -> bool {
        self.configured_port.eq_ignore_ascii_case("AUTO")
    }

    pub fn detect(&self) -> Option<String> {
        let ports = serialport::available_ports().unwrap_or_default();
        (self.detector)(&ports)
    }

    pub fn open(&mut self) -> Result<()> {
        for attempt in 1..=OPEN_ATTEMPTS {
            let port_name = if self.is_auto() {
                match self.detect() {
                    Some(name) => {
                        tracing::debug!("Auto detected COM port: {name}");
                        name
                    }
                    None => {
                        tracing::warn!("Cannot find COM port automatically, retrying ({attempt}/{OPEN_ATTEMPTS})");
                        sleep(OPEN_RETRY_DELAY);
                        continue;
                    }
                }
            } else {
                tracing::debug!("Static COM port: {}", self.configured_port);
                self.configured_port.clone()
            };

            let flow_control = if self.rts_cts {
                serialport::FlowControl::Hardware
            } else {
                serialport::FlowControl::None
            };
            match serialport::new(&port_name, self.baud_rate)
                .timeout(self.timeout)
                .flow_control(flow_control)
                .open()
            {
                Ok(port) => {
                    self.port = Some(port);
                    return Ok(());
                }
                Err(error) => {
                    tracing::warn!("Cannot open COM port {port_name}: {error} - retrying ({attempt}/{OPEN_ATTEMPTS})");
                    sleep(OPEN_RETRY_DELAY);
                }
            }
        }
        bail!(
            "Cannot open COM port after {OPEN_ATTEMPTS} attempts. If the screen is connected, run Configuration again and select the COM port manually"
        )
    }

    pub fn close(&mut self) {
        self.port = None;
    }

    pub fn is_open(&self) -> bool {
        self.port.is_some()
    }

    fn port(&mut self) -> Result<&mut Box<dyn SerialPort>> {
        self.port.as_mut().context("Serial port is not open")
    }

    pub fn write(&mut self, data: &[u8]) -> Result<()> {
        let result = self.port().and_then(|port| {
            port.write_all(data)?;
            if cfg!(target_os = "macos") {
                port.flush()?;
            }
            Ok(())
        });
        if let Err(error) = result {
            tracing::error!("Failed to send serial data to device ({error}). Closing and reopening COM port before retrying once.");
            self.reopen()?;
            self.port()?.write_all(data)?;
        }
        Ok(())
    }

    pub fn read(&mut self, size: usize) -> Result<Vec<u8>> {
        let mut buffer = vec![0u8; size];
        let mut filled = 0;
        let port = self.port()?;
        while filled < size {
            match port.read(&mut buffer[filled..]) {
                Ok(0) => break,
                Ok(count) => filled += count,
                Err(error) if error.kind() == std::io::ErrorKind::TimedOut => break,
                Err(error) => return Err(error.into()),
            }
        }
        buffer.truncate(filled);
        Ok(buffer)
    }

    pub fn read_available(&mut self) -> Result<Vec<u8>> {
        let port = self.port()?;
        let available = port.bytes_to_read()? as usize;
        let mut buffer = vec![0u8; available];
        if available > 0 {
            port.read_exact(&mut buffer)?;
        }
        Ok(buffer)
    }

    pub fn flush_input(&mut self) {
        if let Some(port) = self.port.as_mut() {
            let _ = port.clear(serialport::ClearBuffer::Input);
        }
    }

    fn reopen(&mut self) -> Result<()> {
        self.close();
        sleep(Duration::from_secs(1));
        self.open()
    }
}

pub fn usb_info(port: &SerialPortInfo) -> Option<&UsbPortInfo> {
    match &port.port_type {
        SerialPortType::UsbPort(info) => Some(info),
        _ => None,
    }
}

pub fn find_port(ports: &[SerialPortInfo], matches: impl Fn(&UsbPortInfo) -> bool) -> Option<String> {
    ports
        .iter()
        .find(|port| usb_info(port).is_some_and(&matches))
        .map(|port| port.port_name.clone())
}
