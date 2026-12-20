//! Writes an example ticket to `ticket.png`, to check the template by eye:
//! `cargo run -p bode-backend --example render_ticket [width_dots] [map image]`.

use bode_backend::ticket::{Renderer, TicketData};

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let width = args.next().map_or(Ok(576), |w| w.parse())?;
    let map = args.next().map(std::fs::read).transpose()?;
    let ticket = TicketData {
        map,
        ..TicketData::sample()
    };
    std::fs::write("ticket.png", Renderer::new().render(&ticket, width, None)?)?;
    println!("wrote ticket.png");
    Ok(())
}
