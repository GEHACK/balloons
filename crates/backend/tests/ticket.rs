use bode_backend::ticket::{DEFAULT_TEMPLATE, Renderer, TicketData};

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
        let png = renderer
            .render(&ticket(), width, None)
            .expect("rendering failed");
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
        .render(&ticket, 576, None)
        .expect("rendering failed");
}

#[test]
fn a_map_makes_the_ticket_taller() {
    let renderer = Renderer::new();
    let without = renderer.render(&ticket(), 576, None).unwrap();
    // Any PNG will do as a map: use a ticket.
    let with = TicketData {
        map: Some(without.clone()),
        ..ticket()
    };
    let with = renderer.render(&with, 576, None).unwrap();

    assert!(png_size(&with).1 > png_size(&without).1);
}

#[test]
fn a_map_that_is_no_image_is_left_out() {
    let renderer = Renderer::new();
    let without = renderer.render(&ticket(), 576, None).unwrap();
    let broken = TicketData {
        map: Some(b"<html>Not Found</html>".to_vec()),
        ..ticket()
    };

    let png = renderer
        .render(&broken, 576, None)
        .expect("rendering failed");

    assert_eq!(png_size(&png), png_size(&without));
}

const SHORT: &str = "#set page(width: float(sys.inputs.page_width_mm) * 1mm, height: 10mm)\nCustom";

#[test]
fn a_custom_template_is_used() {
    let renderer = Renderer::new();
    let builtin = renderer.render(&ticket(), 576, None).unwrap();
    let custom = renderer.render(&ticket(), 576, Some(SHORT)).unwrap();

    assert!(png_size(&custom).0.abs_diff(576) <= 1);
    assert!(png_size(&custom).1 < png_size(&builtin).1);
}

#[test]
fn a_broken_custom_template_falls_back_to_the_built_in_one() {
    let renderer = Renderer::new();
    let builtin = renderer.render(&ticket(), 576, None).unwrap();
    let png = renderer.render(&ticket(), 576, Some("#let x = (")).unwrap();

    assert_eq!(png_size(&png), png_size(&builtin));
}

#[test]
fn check_refuses_a_template_that_does_not_compile() {
    let err = Renderer::new().check("#nope", 576).unwrap_err();

    assert!(format!("{err:#}").contains("unknown variable"), "{err:#}");
}

#[test]
fn check_compiles_the_first_solve_variant_too() {
    let template = "#if sys.inputs.first_solve == \"true\" { panic(\"first\") }\nok";

    assert!(Renderer::new().check(template, 576).is_err());
}

#[test]
fn check_compiles_the_map_variant_too() {
    let template = "#if \"map\" in sys.inputs { image(sys.inputs.map, widht: 1cm) }\nok";

    let err = Renderer::new().check(template, 576).unwrap_err();

    assert!(
        format!("{err:#}").contains("unexpected argument"),
        "{err:#}"
    );
}

#[test]
fn check_accepts_the_built_in_template() {
    Renderer::new().check(DEFAULT_TEMPLATE, 576).unwrap();
}
