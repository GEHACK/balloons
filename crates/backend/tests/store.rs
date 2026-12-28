mod common;

use std::collections::{HashMap, HashSet};

use bode_backend::domjudge::Config;
use bode_backend::store::Store;
use bode_core::balloon::Ticket;
use bode_core::map::{MapSettings, MapUrl};
use bode_core::settings::{GroupFilters, PrinterSettings};
use common::fresh_store;

fn sample_config() -> Config {
    Config {
        base_url: "https://dj".to_string(),
        user: "bartjan".to_string(),
        password: "gehack".to_string(),
        contest_id: "euc2027".to_string(),
    }
}

#[tokio::test]
async fn fresh_store_is_empty() {
    let (store, _dir) = fresh_store().await;
    let config = store.domjudge_config().await.unwrap();
    assert_eq!(config, None)
}

#[tokio::test]
async fn set_fresh_config() {
    let (store, _dir) = fresh_store().await;
    let conf = sample_config();
    store.set_domjudge_config(&conf).await.unwrap();
    let conf_in_db = store.domjudge_config().await.unwrap();
    assert_eq!(Some(conf), conf_in_db)
}

#[tokio::test]
async fn changing_config() {
    let (store, _dir) = fresh_store().await;
    let conf = sample_config();
    let conf2 = Config {
        base_url: "https://gehack".to_string(),
        user: "luuk".to_string(),
        password: "loom".to_string(),
        contest_id: "bapc2026".to_string(),
    };
    store.set_domjudge_config(&conf).await.unwrap();
    store.set_domjudge_config(&conf2).await.unwrap();
    let conf_in_db = store.domjudge_config().await.unwrap();
    assert_eq!(Some(conf2), conf_in_db)
}

#[tokio::test]
async fn maps_start_on_without_a_url_and_round_trip() {
    let (store, _dir) = fresh_store().await;
    assert_eq!(
        store.map_settings().await.unwrap(),
        MapSettings {
            enabled: true,
            url: MapUrl::default()
        }
    );

    let url = MapUrl("https://maps.example/{team_id}.png".to_string());
    store.set_map_settings(false, &url).await.unwrap();
    assert_eq!(
        store.map_settings().await.unwrap(),
        MapSettings {
            enabled: false,
            url
        }
    );

    store
        .set_map_settings(true, &MapUrl::default())
        .await
        .unwrap();
    assert_eq!(
        store.map_settings().await.unwrap(),
        MapSettings {
            enabled: true,
            url: MapUrl::default()
        }
    );
}

/// Balloons without a readable submit time, for `mark_seen`.
fn unknown_times<const N: usize>(ids: [u32; N]) -> [(u32, Option<f64>); N] {
    ids.map(|id| (id, None))
}

fn groups(ids: &[&str]) -> HashSet<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

#[tokio::test]
async fn fresh_group_filters_are_empty() {
    let (store, _dir) = fresh_store().await;
    assert_eq!(
        store.group_filters().await.unwrap(),
        GroupFilters::default()
    )
}

#[tokio::test]
async fn group_filters_round_trip() {
    let (store, _dir) = fresh_store().await;
    // Group 9 is in both sets.
    let filters = GroupFilters {
        hidden: groups(&["3", "9"]),
        no_first_solve: groups(&["9", "12"]),
    };
    store.set_group_filters(&filters).await.unwrap();
    assert_eq!(store.group_filters().await.unwrap(), filters)
}

#[tokio::test]
async fn setting_fewer_group_filters_removes_the_rest() {
    let (store, _dir) = fresh_store().await;
    store
        .set_group_filters(&GroupFilters {
            hidden: groups(&["3", "9"]),
            no_first_solve: groups(&["12"]),
        })
        .await
        .unwrap();

    let fewer = GroupFilters {
        hidden: groups(&["9"]),
        no_first_solve: groups(&[]),
    };
    store.set_group_filters(&fewer).await.unwrap();
    assert_eq!(store.group_filters().await.unwrap(), fewer)
}

#[tokio::test]
async fn printer_settings_start_off_and_round_trip() {
    let (store, _dir) = fresh_store().await;
    assert_eq!(
        store.printer_settings().await.unwrap(),
        PrinterSettings::default()
    );

    let settings = PrinterSettings {
        address: "printer:9100".to_string(),
        width_dots: 384,
        auto_print: true,
    };
    store.set_printer_settings(&settings, &[]).await.unwrap();
    assert_eq!(store.printer_settings().await.unwrap(), settings);
}

#[tokio::test]
async fn turning_auto_print_on_marks_the_shown_balloons_as_seen() {
    let (store, _dir) = fresh_store().await;
    let off = PrinterSettings::default();
    let on = PrinterSettings {
        auto_print: true,
        ..off.clone()
    };
    store
        .set_printer_settings(&off, &unknown_times([1]))
        .await
        .unwrap();
    assert_eq!(store.mark_seen(&unknown_times([1])).await.unwrap(), vec![1]);

    store
        .set_printer_settings(&on, &unknown_times([2]))
        .await
        .unwrap();
    assert_eq!(
        store.mark_seen(&unknown_times([2, 3])).await.unwrap(),
        vec![3]
    );

    // Saving while it is already on leaves new balloons alone.
    store
        .set_printer_settings(&on, &unknown_times([4]))
        .await
        .unwrap();
    assert_eq!(store.mark_seen(&unknown_times([4])).await.unwrap(), vec![4]);
}

#[tokio::test]
async fn mark_seen_returns_only_new_balloons() {
    let (store, _dir) = fresh_store().await;
    assert_eq!(
        store.mark_seen(&unknown_times([1, 2])).await.unwrap(),
        vec![1, 2]
    );
    assert_eq!(
        store.mark_seen(&unknown_times([2, 3])).await.unwrap(),
        vec![3]
    );
    let tickets = store.tickets().await.unwrap();
    assert_eq!(tickets.get(&3), Some(&Ticket::NotPrinted));
}

#[tokio::test]
async fn tickets_record_prints_and_failures() {
    let (store, _dir) = fresh_store().await;
    store
        .record_printed(1, "2026-12-01 14:02:33")
        .await
        .unwrap();
    store.record_failed(2, "printer offline").await.unwrap();
    let tickets = store.tickets().await.unwrap();
    assert_eq!(tickets[&1], Ticket::Printed("14:02".to_string()));
    assert_eq!(tickets[&2], Ticket::Failed("printer offline".to_string()));

    // A failed reprint shows the failure; the next success clears it.
    store.record_failed(1, "out of paper").await.unwrap();
    assert_eq!(
        store.tickets().await.unwrap()[&1],
        Ticket::Failed("out of paper".to_string())
    );
    store
        .record_printed(1, "2026-12-01 15:10:00")
        .await
        .unwrap();
    assert_eq!(
        store.tickets().await.unwrap()[&1],
        Ticket::Printed("15:10".to_string())
    );
}

#[tokio::test]
async fn a_first_solve_never_moves_and_is_forgotten_with_the_contest_or_filters() {
    let (store, _dir) = fresh_store().await;
    store.set_domjudge_config(&sample_config()).await.unwrap();
    record(&store, "p", "t1").await;
    record(&store, "p", "t2").await;
    let expected = HashMap::from([("p".to_string(), "t1".to_string())]);
    assert_eq!(store.first_solves().await.unwrap(), expected);

    store.clear_contest().await.unwrap();
    assert!(store.first_solves().await.unwrap().is_empty());

    // Saving unchanged settings keeps them.
    record(&store, "p", "t1").await;
    store
        .set_group_filters(&GroupFilters::default())
        .await
        .unwrap();
    assert_eq!(store.first_solves().await.unwrap(), expected);
    let new_password = Config {
        password: "other".to_string(),
        ..sample_config()
    };
    store.set_domjudge_config(&new_password).await.unwrap();
    assert_eq!(store.first_solves().await.unwrap(), expected);

    let hidden = GroupFilters {
        hidden: HashSet::from(["jury".to_string()]),
        ..Default::default()
    };
    store.set_group_filters(&hidden).await.unwrap();
    assert!(store.first_solves().await.unwrap().is_empty());

    record(&store, "p", "t1").await;
    let other_contest = Config {
        contest_id: "other".to_string(),
        ..sample_config()
    };
    store.set_domjudge_config(&other_contest).await.unwrap();
    assert!(store.first_solves().await.unwrap().is_empty());
}

#[tokio::test]
async fn first_solves_found_before_a_save_are_not_kept() {
    let (store, _dir) = fresh_store().await;
    store.set_domjudge_config(&sample_config()).await.unwrap();
    let solve = [("p".to_string(), "t1".to_string())];
    let old_filters = GroupFilters::default();
    let hidden = GroupFilters {
        hidden: HashSet::from(["jury".to_string()]),
        ..Default::default()
    };
    store.set_group_filters(&hidden).await.unwrap();

    // A refresh that read the old filters finishes after the save.
    store
        .record_first_solves(&solve, &old_filters, &sample_config())
        .await
        .unwrap();
    assert!(store.first_solves().await.unwrap().is_empty());

    // Likewise for a refresh of another contest.
    let other_contest = Config {
        contest_id: "other".to_string(),
        ..sample_config()
    };
    store
        .record_first_solves(&solve, &hidden, &other_contest)
        .await
        .unwrap();
    assert!(store.first_solves().await.unwrap().is_empty());
}

/// Records a first solve as a refresh would, with the stored settings.
async fn record(store: &Store, problem: &str, team: &str) {
    let filters = store.group_filters().await.unwrap();
    let config = store.domjudge_config().await.unwrap().unwrap();
    store
        .record_first_solves(
            &[(problem.to_string(), team.to_string())],
            &filters,
            &config,
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn clear_contest_forgets_print_jobs_but_not_job_ids_or_known_tickets() {
    let (store, _dir) = fresh_store().await;
    store.mark_seen(&unknown_times([1, 2])).await.unwrap();
    store
        .forget_other_contest(&HashMap::from([(1, 10.0)]))
        .await
        .unwrap();
    let old = store
        .add_print_job(Some("Team"), None, "2026-01-01 10:00:00")
        .await
        .unwrap();

    store.clear_contest().await.unwrap();

    assert!(store.print_jobs().await.unwrap().is_empty());
    assert_eq!(store.mark_seen(&unknown_times([1, 2])).await.unwrap(), [2]);
    let new = store
        .add_print_job(None, None, "2026-01-02 10:00:00")
        .await
        .unwrap();
    assert!(new > old);
}

#[tokio::test]
async fn a_reused_balloon_id_forgets_the_other_contest() {
    let (store, _dir) = fresh_store().await;
    store.set_domjudge_config(&sample_config()).await.unwrap();
    store.mark_seen(&unknown_times([1, 2, 3])).await.unwrap();
    let listed = HashMap::from([(1, 10.0), (2, 20.0), (3, 30.0)]);
    store.forget_other_contest(&listed).await.unwrap();
    record(&store, "p", "t1").await;

    store.forget_other_contest(&listed).await.unwrap();
    assert_eq!(store.tickets().await.unwrap().len(), 3);
    assert_eq!(store.first_solves().await.unwrap().len(), 1);

    store
        .forget_other_contest(&HashMap::from([(1, 99.0)]))
        .await
        .unwrap();
    assert!(store.tickets().await.unwrap().is_empty());
    assert!(store.first_solves().await.unwrap().is_empty());
}

#[tokio::test]
async fn one_changed_submit_time_forgets_only_that_ticket() {
    let (store, _dir) = fresh_store().await;
    store.set_domjudge_config(&sample_config()).await.unwrap();
    store.mark_seen(&unknown_times([1, 2])).await.unwrap();
    store
        .forget_other_contest(&HashMap::from([(1, 10.0), (2, 20.0)]))
        .await
        .unwrap();
    record(&store, "p", "t1").await;

    store
        .forget_other_contest(&HashMap::from([(1, 10.0), (2, 99.0)]))
        .await
        .unwrap();
    let tickets = store.tickets().await.unwrap();
    assert_eq!(tickets.keys().collect::<Vec<_>>(), [&1]);
    assert_eq!(store.first_solves().await.unwrap().len(), 1);
}

#[tokio::test]
async fn balloons_shown_when_auto_print_turns_on_know_their_submit_time() {
    let (store, _dir) = fresh_store().await;
    // Balloon 2 already has a row without a time, as a queued ticket does.
    store.record_failed(2, "queued").await.unwrap();
    let on = PrinterSettings {
        auto_print: true,
        ..Default::default()
    };
    let shown = [(1, Some(10.0)), (2, Some(20.0))];
    store.set_printer_settings(&on, &shown).await.unwrap();

    // The next contest's balloons, before any refresh listed the old ones.
    store
        .forget_other_contest(&HashMap::from([(1, 99.0), (2, 98.0)]))
        .await
        .unwrap();
    let next = [(1, Some(99.0)), (2, Some(98.0))];
    assert_eq!(store.mark_seen(&next).await.unwrap(), [1, 2]);
}

#[tokio::test]
async fn the_ticket_template_starts_built_in_and_round_trips() {
    let (store, _dir) = fresh_store().await;
    assert_eq!(store.ticket_template().await.unwrap(), None);

    store.set_ticket_template(Some("x")).await.unwrap();
    assert_eq!(store.ticket_template().await.unwrap().as_deref(), Some("x"));

    store.set_ticket_template(None).await.unwrap();
    assert_eq!(store.ticket_template().await.unwrap(), None);
}
