//! Sends a rendered ticket to the ESC/POS printer over the network.

use anyhow::Context;
use bode_core::settings::PrinterSettings;
use escpos::driver::NetworkDriver;
use escpos::printer::Printer;
use escpos::utils::{BitImageOption, BitImageSize, Protocol};
use std::net::ToSocketAddrs;
use std::time::Duration;

/// How long connecting and each write may take.
const TIMEOUT: Duration = Duration::from_secs(5);

/// Prints `png` (as wide as the print head) and cuts the paper. Blocking: call
/// it from a blocking task.
pub fn print_png(settings: &PrinterSettings, png: &[u8]) -> anyhow::Result<()> {
    let (host, port) = settings.host_port().map_err(anyhow::Error::msg)?;
    // The driver only takes an IP address, so look up host names here.
    let ip = (host.as_str(), port)
        .to_socket_addrs()
        .with_context(|| format!("looking up the printer {host}"))?
        .min_by_key(|addr| !addr.is_ipv4())
        .with_context(|| format!("the printer {host} has no address"))?
        .ip();
    let driver = NetworkDriver::open(&ip.to_string(), port, Some(TIMEOUT))
        .with_context(|| format!("connecting to the printer at {host}:{port}"))?;
    let image = BitImageOption::new(
        Some(u32::from(settings.width_dots)),
        None,
        BitImageSize::Normal,
    )
    .context("image options")?;
    Printer::new(driver, Protocol::default(), None)
        .init()?
        .bit_image_from_bytes_option(png, image)?
        .feeds(3)?
        .partial_cut()?
        .print()
        .with_context(|| format!("sending the ticket to {host}:{port}"))?;
    Ok(())
}
