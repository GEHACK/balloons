use bode_backend::printer::print_png;
use bode_backend::ticket::{Renderer, TicketData};
use bode_core::settings::PrinterSettings;
use std::io::Read;
use std::net::TcpListener;

fn png() -> Vec<u8> {
    let ticket = TicketData {
        balloon_id: 7,
        problem_label: "A".into(),
        team_name: "Team".into(),
        location: None,
        first_solve: false,
        solved: vec![("A".into(), false)],
        issued_at: "01-12-2026 14:02".into(),
        map: None,
    };
    Renderer::new().render(&ticket, 384, None).unwrap()
}

fn settings(address: String) -> PrinterSettings {
    PrinterSettings {
        address,
        width_dots: 384,
        auto_print: false,
    }
}

#[test]
fn sends_a_raster_image_and_cuts() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("localhost:{}", listener.local_addr().unwrap().port());
    let printer = std::thread::spawn(move || {
        let (mut connection, _) = listener.accept().unwrap();
        let mut received = Vec::new();
        connection.read_to_end(&mut received).unwrap();
        received
    });

    print_png(&settings(address), &png()).expect("printing failed");
    let received = printer.join().unwrap();

    let raster = received.windows(3).position(|w| w == b"\x1dv0");
    let cut = received.windows(2).rposition(|w| w == b"\x1dV");
    assert!(raster.is_some(), "no GS v 0 raster image");
    assert!(cut > raster, "no cut after the image");
    // 384 dots wide is 48 bytes per row: GS v 0 m xL xH.
    let at = raster.unwrap();
    assert_eq!(&received[at + 4..at + 6], &[48, 0]);
}

#[test]
fn unreachable_printer_fails() {
    // Bind and drop to find a port nothing listens on.
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    assert!(print_png(&settings(address), &png()).is_err());
}
