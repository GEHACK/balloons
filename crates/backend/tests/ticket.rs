use bode_backend::ticket::{Renderer, TicketData};

fn ticket() -> TicketData {
    TicketData {
        balloon_id: 42,
        problem_label: "C".into(),
        team_name: "Eindhoven University of Technology".into(),
        location: Some("1.23".into()),
        first_solve: false,
        solved: vec![("A".into(), true), ("C".into(), false)],
        issued_at: "01-12-2026 14:02".into(),
        map: None,
    }
}

/// Width and height from the PNG header.
fn png_size(png: &[u8]) -> (u32, u32) {
    assert_eq!(&png[1..4], b"PNG");
    let be = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (be(16), be(20))
}

#[test]
fn renders_as_wide_as_the_print_head() {
    let renderer = Renderer::new();
    for width in [576, 384] {
        let png = renderer.render(&ticket(), width).expect("rendering failed");
        let (w, h) = png_size(&png);
        assert!(w.abs_diff(u32::from(width)) <= 1, "{w} dots for {width}");
        assert!(h > w, "a ticket is taller than wide, got {w}x{h}");
    }
}

#[test]
fn renders_without_a_location() {
    let ticket = TicketData {
        location: None,
        ..ticket()
    };
    Renderer::new()
        .render(&ticket, 576)
        .expect("rendering failed");
}

#[test]
fn a_map_makes_the_ticket_taller() {
    let renderer = Renderer::new();
    let without = renderer.render(&ticket(), 576).unwrap();
    // Any PNG will do as a map: use a ticket.
    let with = TicketData {
        map: Some(without.clone()),
        ..ticket()
    };
    let with = renderer.render(&with, 576).unwrap();

    assert!(png_size(&with).1 > png_size(&without).1);
}

#[test]
fn a_map_that_is_no_image_is_left_out() {
    let renderer = Renderer::new();
    let without = renderer.render(&ticket(), 576).unwrap();
    let broken = TicketData {
        map: Some(b"<html>Not Found</html>".to_vec()),
        ..ticket()
    };

    let png = renderer.render(&broken, 576).expect("rendering failed");

    assert_eq!(png_size(&png), png_size(&without));
}
