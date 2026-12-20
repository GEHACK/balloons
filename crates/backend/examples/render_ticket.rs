//! Writes an example ticket to `ticket.png`, to check the template by eye:
//! `cargo run -p bode-backend --example render_ticket [width_dots] [map image]`.

use bode_backend::ticket::{Renderer, TicketData};

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let width = args.next().map_or(Ok(576), |w| w.parse())?;
    let map = args.next().map(std::fs::read).transpose()?;
    let ticket = TicketData {
        balloon_id: 41,
        problem_label: "C".into(),
        team_name: "Eindhoven University of Technology".into(),
        location: Some("MetaForum 7".into()),
        first_solve: false,
        solved: vec![("A".into(), true), ("B".into(), true), ("C".into(), false)],
        issued_at: "01-12-2026 14:02".into(),
        map,
    };
    std::fs::write("ticket.png", Renderer::new().render(&ticket, width)?)?;
    println!("wrote ticket.png");
    Ok(())
}
