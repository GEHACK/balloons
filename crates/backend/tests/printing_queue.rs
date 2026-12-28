//! The print queue through its public API: the template check, the test print
//! and tickets with a map, each against a fake printer and a fake map server.

mod common;

use bode_backend::{printing::Printing, store::Store, tracker::Tracker};
use bode_core::{balloon::Ticket, map::MapUrl, settings::PrinterSettings};
use common::{FakeBalloon, FakeDomjudge, FakePrinter, config, fresh_store};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::{Instant, sleep, timeout};

/// A ticket that is the map when there is one, so a map shows in the size.
const MAP_TEMPLATE: &str = r#"
#let map = sys.inputs.at("map", default: none)
#set page(width: float(sys.inputs.at("page_width_mm")) * 1mm, height: auto, margin: 0pt)
#if map == none [no map] else [#image(map, width: 100%)]
"#;

/// A tall black page: the image the fake map server serves.
const IMAGE_TEMPLATE: &str = r#"
#set page(width: float(sys.inputs.at("page_width_mm")) * 1mm, height: 30mm, margin: 0pt)
#rect(width: 100%, height: 100%, fill: black)
"#;

struct Bode {
    store: Store,
    _dir: TempDir,
    printing: Arc<Printing>,
    printer: FakePrinter,
}

/// A print queue (not the tracker) on a store with a 384 dots printer at the
/// fake printer.
async fn bode_with(address: Option<String>) -> Bode {
    let (store, dir) = fresh_store().await;
    let printer = FakePrinter::start().await;
    let settings = PrinterSettings {
        address: address.unwrap_or_else(|| printer.address.clone()),
        width_dots: 384,
        auto_print: false,
    };
    store.set_printer_settings(&settings, &[]).await.unwrap();
    let tracker = Arc::new(Tracker::new(store.clone()));
    let (printing, queue) = Printing::new(store.clone(), tracker);
    let printing = Arc::new(printing);
    tokio::spawn(printing.clone().run(queue));
    Bode {
        store,
        _dir: dir,
        printing,
        printer,
    }
}

async fn wait_for(what: &str, mut check: impl AsyncFnMut() -> bool) {
    let waiting = async {
        while !check().await {
            sleep(Duration::from_millis(50)).await;
        }
    };
    timeout(Duration::from_secs(20), waiting)
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
}

/// The address of a port nothing listens on.
fn closed_port() -> String {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string()
}

fn png_width(png: &[u8]) -> u32 {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
    u32::from_be_bytes(png[16..20].try_into().unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn check_template_renders_a_good_template_at_the_paper_width() {
    let bode = bode_with(None).await;
    let png = bode.printing.check_template(IMAGE_TEMPLATE.into()).await;
    assert_eq!(png_width(&png.unwrap()), 384);
}

#[tokio::test(flavor = "multi_thread")]
async fn check_template_reports_the_typst_problem() {
    let bode = bode_with(None).await;
    let err = bode
        .printing
        .check_template("#nope".into())
        .await
        .unwrap_err();
    assert!(format!("{err:#}").contains("nope"), "{err:#}");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_print_sends_the_sample_ticket_and_cuts() {
    let bode = bode_with(None).await;
    bode.printing
        .test_print(IMAGE_TEMPLATE.into())
        .await
        .expect("test print failed");

    wait_for("the printer to get the ticket", async || {
        !bode.printer.received().is_empty()
    })
    .await;
    let received = bode.printer.received();
    assert_eq!(received.len(), 1);
    let raster = received[0].windows(3).position(|w| w == b"\x1dv0");
    let cut = received[0].windows(2).rposition(|w| w == b"\x1dV");
    assert!(raster.is_some(), "no GS v 0 raster image");
    assert!(cut > raster, "no cut after the image");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_print_fails_on_a_closed_port_and_on_a_bad_template() {
    let bode = bode_with(Some(closed_port())).await;
    assert!(
        bode.printing
            .test_print(IMAGE_TEMPLATE.into())
            .await
            .is_err()
    );

    let bode = bode_with(None).await;
    assert!(bode.printing.test_print("#nope".into()).await.is_err());
    assert!(bode.printer.received().is_empty(), "printed a bad template");
}

/// Answers every request with `status` and `body`; returns the base URL and how
/// many requests it got.
async fn map_server(status: &'static str, body: Vec<u8>) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            counter.fetch_add(1, Ordering::SeqCst);
            let mut request = [0; 4096];
            let _ = socket.read(&mut request).await;
            let head = format!(
                "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(&body).await;
        }
    });
    (url, requests)
}

/// A DOMjudge with one balloon, id 1 of team `t1`, and a tracker that has seen it.
async fn tracker_with_a_balloon(store: &Store) -> (Arc<Tracker>, FakeDomjudge) {
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1"))
        .team("t1", &[])
        .submissions("[]")
        .judgements("[]")
        .default_body("[]");
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    let tracker = Arc::new(Tracker::new(store.clone()));
    let runner = tracker.clone();
    tokio::spawn(async move { runner.run().await });
    wait_for("the balloon to show up", async || {
        !tracker.snapshot().balloons.is_empty()
    })
    .await;
    (tracker, fake)
}

/// Prints balloon 1 through the queue with `MAP_TEMPLATE`, with maps from a
/// server answering `map` (status and body) if there is one and `enabled`.
/// Returns what the printer got and how often the map server was asked.
async fn print_ticket(map: Option<(&'static str, Vec<u8>)>, enabled: bool) -> (Vec<u8>, usize) {
    let (store, dir) = fresh_store().await;
    let printer = FakePrinter::start().await;
    let settings = PrinterSettings {
        address: printer.address.clone(),
        width_dots: 384,
        auto_print: false,
    };
    store.set_printer_settings(&settings, &[]).await.unwrap();
    store.set_ticket_template(Some(MAP_TEMPLATE)).await.unwrap();
    let requests = match map {
        Some((status, body)) => {
            let (url, requests) = map_server(status, body).await;
            let url = MapUrl(format!("{url}/{{team_id}}.png"));
            store.set_map_settings(enabled, &url).await.unwrap();
            requests
        }
        None => Arc::default(),
    };
    let (tracker, _fake) = tracker_with_a_balloon(&store).await;
    let (printing, queue) = Printing::new(store.clone(), tracker);
    let printing = Arc::new(printing);
    tokio::spawn(printing.clone().run(queue));

    printing.print(1).await;
    wait_for("the ticket to be printed", async || {
        matches!(
            store.tickets().await.unwrap().get(&1),
            Some(Ticket::Printed(_))
        )
    })
    .await;
    wait_for("the printer to get the ticket", async || {
        !printer.received().is_empty()
    })
    .await;
    let received = printer.received();
    assert_eq!(received.len(), 1, "one ticket");
    drop(dir);
    (received[0].clone(), requests.load(Ordering::SeqCst))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_ticket_gets_its_team_map_once_and_prints_without_it_when_missing() {
    let image = bode_with(None)
        .await
        .printing
        .check_template(IMAGE_TEMPLATE.into())
        .await
        .unwrap();

    let (plain, asked) = print_ticket(Some(("200 OK", image.clone())), false).await;
    assert_eq!(asked, 0, "maps are off");

    let (with_map, asked) = print_ticket(Some(("200 OK", image)), true).await;
    assert_eq!(asked, 1, "one request per ticket");
    assert!(
        with_map.len() > plain.len() + 1000,
        "the map is not on the ticket: {} vs {} bytes",
        with_map.len(),
        plain.len()
    );

    let (missing, asked) = print_ticket(Some(("404 Not Found", b"nope".to_vec())), true).await;
    assert_eq!(asked, 1);
    assert_eq!(missing, plain, "a missing map prints the ticket without it");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bad_printer_address_fails_the_ticket_without_retrying() {
    // Retrying would take 1 + 2 + 4 seconds.
    for address in ["", "printer:nope"] {
        let bode = bode_with(Some(address.into())).await;
        let (tracker, _fake) = tracker_with_a_balloon(&bode.store).await;
        let (printing, queue) = Printing::new(bode.store.clone(), tracker);
        let printing = Arc::new(printing);
        tokio::spawn(printing.clone().run(queue));

        let started = Instant::now();
        printing.print(1).await;
        wait_for("the ticket to fail", async || {
            matches!(
                bode.store.tickets().await.unwrap().get(&1),
                Some(Ticket::Failed(e)) if e.contains("rinter address")
            )
        })
        .await;
        assert!(started.elapsed() < Duration::from_secs(3), "{address:?}");
        assert!(bode.printer.received().is_empty());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_ticket_still_queued_when_bode_restarts_shows_as_failed() {
    let (store, _dir) = fresh_store().await;
    let (tracker, _fake) = tracker_with_a_balloon(&store).await;
    // `run` is never spawned: the ticket stays queued.
    let (printing, _queue) = Printing::new(store.clone(), tracker.clone());
    printing.print(1).await;
    assert_eq!(tracker.snapshot().balloons[0].ticket, Ticket::Printing);

    let restarted = Arc::new(Tracker::new(store.clone()));
    let runner = restarted.clone();
    tokio::spawn(async move { runner.run().await });
    wait_for("the balloon to show up again", async || {
        !restarted.snapshot().balloons.is_empty()
    })
    .await;
    let ticket = restarted.snapshot().balloons[0].ticket.clone();
    assert!(
        matches!(&ticket, Ticket::Failed(e) if e.contains("restarted")),
        "{ticket:?}"
    );
}
