//! Renders a balloon's ticket from `templates/balloon.typ` to a PNG as wide as
//! the print head. Template, barcode package and fonts are compiled into the
//! binary, so the server needs neither files nor internet to print.

use anyhow::{Context, anyhow};
use bode_core::balloon::Balloon;
use typst::foundations::{Bytes, Dict, IntoValue, Str};
use typst_as_lib::TypstEngine;
use typst_as_lib::TypstTemplateMainFile;
use typst_layout::PagedDocument;
use typst_render::RenderOptions;

pub const DEFAULT_TEMPLATE: &str = include_str!("../../../templates/balloon.typ");
const TIAOMA: &str = include_str!("../../../templates/tiaoma/lib.typ");
const TIAOMA_PLUGIN: &[u8] = include_bytes!("../../../templates/tiaoma/zint_typst_plugin.wasm");
const FONTS: [&[u8]; 2] = [
    include_bytes!("../../../templates/fonts/LiberationSans-Regular.ttf"),
    include_bytes!("../../../templates/fonts/LiberationSans-Bold.ttf"),
];

/// Thermal printers print at 203 dots per inch.
const DPI: f64 = 203.0;

/// What goes on a ticket.
#[derive(Debug, Clone, PartialEq)]
pub struct TicketData {
    pub balloon_id: u32,
    pub problem_label: String,
    pub team_name: String,
    pub location: Option<String>,
    pub first_solve: bool,
    /// The team's solved problems, sorted, with whether each is delivered.
    pub solved: Vec<(String, bool)>,
    /// When the ticket is printed, as shown on it.
    pub issued_at: String,
    /// An image of where the team sits, if there is one.
    pub map: Option<Vec<u8>>,
}

impl TicketData {
    /// An example ticket, for previews and test prints.
    pub fn sample() -> TicketData {
        TicketData {
            balloon_id: 41,
            problem_label: "C".into(),
            team_name: "Eindhoven University of Technology".into(),
            location: Some("MetaForum 7".into()),
            first_solve: false,
            solved: vec![("A".into(), true), ("B".into(), true), ("C".into(), false)],
            issued_at: "01-12-2026 14:02".into(),
            map: None,
        }
    }

    /// `all` is every balloon Bode knows, for the team's other solves.
    pub fn new(balloon: &Balloon, all: &[Balloon], issued_at: String) -> Self {
        let mut solved: Vec<(String, bool)> = all
            .iter()
            .filter(|b| b.team_id == balloon.team_id)
            .map(|b| (b.problem_label.clone(), b.done))
            .collect();
        solved.sort();
        TicketData {
            balloon_id: balloon.id,
            problem_label: balloon.problem_label.clone(),
            team_name: balloon.team_name.clone(),
            location: balloon.location.clone(),
            first_solve: balloon.first_solve,
            solved,
            issued_at,
            map: None,
        }
    }

    fn inputs(&self, width_dots: u16) -> Dict {
        let labels = |delivered: Option<bool>| {
            self.solved
                .iter()
                .filter(|(_, done)| delivered.is_none_or(|d| d == *done))
                .map(|(label, _)| label.as_str())
                .collect::<Vec<_>>()
                .join(",")
        };
        let page_width_mm = f64::from(width_dots) / DPI * 25.4;
        [
            ("datetime", self.issued_at.clone()),
            ("ticket_id", self.balloon_id.to_string()),
            ("problem", self.problem_label.clone()),
            ("team_name", self.team_name.clone()),
            ("location", self.location.clone().unwrap_or_default()),
            ("balloons", labels(None)),
            ("delivered", labels(Some(true))),
            ("in_delivery", labels(Some(false))),
            ("first_solve", self.first_solve.to_string()),
            ("page_width_mm", page_width_mm.to_string()),
        ]
        .into_iter()
        .map(|(key, value)| (Str::from(key), value.into_value()))
        .chain(
            self.map
                .clone()
                .map(|map| (Str::from("map"), Bytes::new(map).into_value())),
        )
        .collect()
    }
}

fn engine(template: &str) -> TypstEngine<TypstTemplateMainFile> {
    TypstEngine::builder()
        .main_file(template)
        .fonts(FONTS)
        .with_static_source_file_resolver([("tiaoma/lib.typ", TIAOMA)])
        .with_static_file_resolver([("tiaoma/zint_typst_plugin.wasm", TIAOMA_PLUGIN)])
        .build()
}

/// Compiles tickets. The built-in template's engine is built once; a custom
/// template gets a fresh engine per call (no IO, and prints are rare).
pub struct Renderer {
    builtin: TypstEngine<TypstTemplateMainFile>,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    pub fn new() -> Self {
        Renderer {
            builtin: engine(DEFAULT_TEMPLATE),
        }
    }

    /// A black-on-white PNG exactly `width_dots` wide, with `template` (a
    /// custom one), falling back to the built-in template when it fails: a
    /// ticket always comes out. A map Typst can't use (not an image) is left
    /// out rather than failing the ticket. CPU-heavy: call it from a blocking
    /// task.
    pub fn render(
        &self,
        ticket: &TicketData,
        width_dots: u16,
        template: Option<&str>,
    ) -> anyhow::Result<Vec<u8>> {
        if let Some(template) = template {
            match render_with(&engine(template), ticket, width_dots) {
                Ok(png) => return Ok(png),
                Err(e) => eprintln!(
                    "ticket of balloon {}: printing with the built-in template, the custom one failed: {e:#}",
                    ticket.balloon_id
                ),
            }
        }
        render_with(&self.builtin, ticket, width_dots)
    }

    /// The sample ticket, a first solve so its banner shows, rendered with
    /// `template` without any fallback. It also compiles a second ticket (no
    /// first solve, no location, with a map), because Typst only evaluates the
    /// branches a ticket takes.
    pub fn check(&self, template: &str, width_dots: u16) -> anyhow::Result<Vec<u8>> {
        let engine = engine(template);
        let first = TicketData {
            first_solve: true,
            ..TicketData::sample()
        };
        let png = render_as_is(&engine, &first, width_dots)?;
        // Any PNG will do as a map: use the first ticket.
        let plain = TicketData {
            location: None,
            map: Some(png.clone()),
            ..TicketData::sample()
        };
        render_as_is(&engine, &plain, width_dots)?;
        Ok(png)
    }
}

/// Retries without the map when the ticket fails with one.
fn render_with(
    engine: &TypstEngine<TypstTemplateMainFile>,
    ticket: &TicketData,
    width_dots: u16,
) -> anyhow::Result<Vec<u8>> {
    match render_as_is(engine, ticket, width_dots) {
        Err(e) if ticket.map.is_some() => {
            eprintln!(
                "ticket of balloon {}: printing without its map: {e:#}",
                ticket.balloon_id
            );
            let without_map = TicketData {
                map: None,
                ..ticket.clone()
            };
            render_as_is(engine, &without_map, width_dots)
        }
        result => result,
    }
}

fn render_as_is(
    engine: &TypstEngine<TypstTemplateMainFile>,
    ticket: &TicketData,
    width_dots: u16,
) -> anyhow::Result<Vec<u8>> {
    let document: PagedDocument = engine
        .compile_with_input(ticket.inputs(width_dots))
        .output
        .map_err(|e| anyhow!("{e}"))
        .context("compiling the ticket template")?;
    let page = document
        .pages()
        .first()
        .context("the ticket template has no page")?;
    let options = RenderOptions {
        pixel_per_pt: (DPI / 72.0).into(),
        render_bleed: false,
    };
    let mut pixmap = typst_render::render(page, &options);
    // Transparent areas become white paper; the pixels are premultiplied.
    for pixel in pixmap.data_mut().as_chunks_mut::<4>().0 {
        let paper = 255 - pixel[3];
        for channel in &mut pixel[..3] {
            *channel += paper;
        }
        pixel[3] = 255;
    }
    pixmap.encode_png().context("encoding the ticket as PNG")
}
