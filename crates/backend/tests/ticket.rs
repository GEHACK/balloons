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
fn a_letter_with_a_tail_pushes_the_team_name_down() {
    let renderer = Renderer::new();
    let c = renderer.render(&ticket(), 576, None).unwrap();
    let q = TicketData {
        problem_label: "Q".into(),
        ..ticket()
    };
    let q = renderer.render(&q, 576, None).unwrap();

    // The Q's tail hangs 58 dots lower than the bottom of the C.
    assert!(png_size(&q).1 > png_size(&c).1 + 50);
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

/// Renders `body` as a custom template on a 10 mm tall page. A template that
/// fails (a failed `assert`) falls back to the tall built-in one, so a short
/// PNG proves every assertion in `body` held.
fn assert_template_holds(body: &str, ticket: &TicketData, width: u16) {
    let template = format!(
        "#set page(width: float(sys.inputs.page_width_mm) * 1mm, height: 10mm)\n#let i = sys.inputs\n{body}\nok"
    );
    let png = Renderer::new()
        .render(ticket, width, Some(&template))
        .unwrap();
    // 10 mm is 80 dots; the built-in ticket is taller than wide.
    assert!(png_size(&png).1 < 100, "the template's assertions failed");
}

#[test]
fn a_custom_template_gets_the_ticket_in_its_inputs() {
    let ticket = TicketData {
        solved: vec![
            ("A".into(), true),
            ("B".into(), false),
            ("C".into(), true),
            ("D".into(), false),
        ],
        ..ticket()
    };
    assert_template_holds(
        r#"#assert.eq(i.datetime, "01-12-2026 14:02")
#assert.eq(i.ticket_id, "42")
#assert.eq(i.problem, "C")
#assert.eq(i.team_name, "Eindhoven University of Technology")
#assert.eq(i.location, "1.23")
#assert.eq(i.first_solve, "false")
#assert.eq(i.balloons, "A,B,C,D")
#assert.eq(i.delivered, "A,C")
#assert.eq(i.in_delivery, "B,D")
#assert(not ("map" in i))"#,
        &ticket,
        576,
    );
}

#[test]
fn a_custom_template_gets_an_empty_location_and_the_map_when_there_is_one() {
    let ticket = TicketData {
        location: None,
        first_solve: true,
        map: Some(b"map bytes".to_vec()),
        ..ticket()
    };
    assert_template_holds(
        r#"#assert.eq(i.location, "")
#assert.eq(i.first_solve, "true")
#assert.eq(i.map, bytes("map bytes"))"#,
        &ticket,
        576,
    );
}

#[test]
fn a_custom_template_gets_the_print_head_width_in_millimetres() {
    // 203 dots per inch: 576 dots are 72.07 mm and 384 dots 48.05 mm.
    for (width, mm) in [(576, 72.07), (384, 48.05)] {
        assert_template_holds(
            &format!("#assert(calc.abs(float(i.page_width_mm) - {mm}) < 0.01)"),
            &ticket(),
            width,
        );
    }
}

#[test]
fn check_renders_the_map_variant_without_a_location() {
    // The map variant is the only one with a map and must have no location.
    let template = "#if \"map\" in sys.inputs { assert.eq(sys.inputs.location, \"\") }\nok";

    Renderer::new().check(template, 576).unwrap();
}

#[test]
fn unpainted_paper_prints_white() {
    let blank = "#set page(width: 20mm, height: 10mm)\nok";
    let white = "#set page(width: 20mm, height: 10mm, fill: white)\nok";
    let renderer = Renderer::new();

    let blank = renderer.render(&ticket(), 576, Some(blank)).unwrap();
    let white = renderer.render(&ticket(), 576, Some(white)).unwrap();

    assert_eq!(blank, white);
}
