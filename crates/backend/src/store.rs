//! Bode's own state in SQLite. Opening a store runs the migrations.

use crate::domjudge::Config;
use bode_core::balloon::Ticket;
use bode_core::map::{MapSettings, MapUrl};
use bode_core::print_job::PrintJob;
use bode_core::settings::{GroupFilters, PrinterSettings};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::collections::HashMap;
use std::path::Path;
pub use tower_sessions_sqlx_store::SqliteStore;

// Values of `group_filters.filter`. They must match the CHECK constraint in the
// init migration.
const HIDDEN: &str = "hidden";
const NO_FIRST_SOLVE: &str = "no_first_solve";

#[derive(Clone)]
pub struct Store {
    pool: SqlitePool,
}

impl Store {
    pub async fn open(path: impl AsRef<Path>) -> Result<Store, sqlx::Error> {
        let opts = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(opts).await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Store { pool })
    }

    /// Login sessions, in tower-sessions' own `tower_sessions` table: it
    /// creates that table itself, outside `migrations/`.
    pub async fn sessions(&self) -> Result<SqliteStore, sqlx::Error> {
        let sessions = SqliteStore::new(self.pool.clone());
        sessions.migrate().await?;
        Ok(sessions)
    }

    /// `None` until a connection is configured.
    pub async fn domjudge_config(&self) -> Result<Option<Config>, sqlx::Error> {
        sqlx::query_as!(
            Config,
            "SELECT base_url, user, password, contest_id FROM domjudge_connection"
        )
        .fetch_optional(&self.pool)
        .await
    }

    /// Forgets the first solves when the server or contest changes: another
    /// contest's problem ids can collide.
    pub async fn set_domjudge_config(&self, config: &Config) -> Result<(), sqlx::Error> {
        let same_contest = self
            .domjudge_config()
            .await?
            .is_some_and(|old| old.same_contest(config));
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "INSERT INTO domjudge_connection (id, base_url, user, password, contest_id)
             VALUES (1, ?, ?, ?, ?)
             ON CONFLICT (id) DO UPDATE SET
               base_url = excluded.base_url,
               user = excluded.user,
               password = excluded.password,
               contest_id = excluded.contest_id",
            config.base_url,
            config.user,
            config.password,
            config.contest_id,
        )
        .execute(&mut *tx)
        .await?;
        if !same_contest {
            sqlx::query!("DELETE FROM first_solves")
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await
    }

    /// Whether tickets get a map, and the URL they get it from. The row always
    /// exists: the migration inserts it with defaults.
    pub async fn map_settings(&self) -> Result<MapSettings, sqlx::Error> {
        let row = sqlx::query!(r#"SELECT map AS "map: bool", map_url FROM settings"#)
            .fetch_one(&self.pool)
            .await?;
        Ok(MapSettings {
            enabled: row.map,
            url: MapUrl(row.map_url),
        })
    }

    pub async fn set_map_settings(&self, enabled: bool, url: &MapUrl) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE settings SET map = ?, map_url = ?", enabled, url.0)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// The ticket template from the settings, `None` for the built-in one.
    pub async fn ticket_template(&self) -> Result<Option<String>, sqlx::Error> {
        sqlx::query_scalar!(r#"SELECT ticket_template AS "ticket_template?" FROM settings"#)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn set_ticket_template(&self, template: Option<&str>) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE settings SET ticket_template = ?", template)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// The row always exists: the migration inserts it with defaults.
    pub async fn printer_settings(&self) -> Result<PrinterSettings, sqlx::Error> {
        let row = sqlx::query!(
            r#"SELECT address, width_dots AS "width_dots: u16", auto_print AS "auto_print: bool"
               FROM printer"#
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(PrinterSettings {
            address: row.address,
            width_dots: row.width_dots,
            auto_print: row.auto_print,
        })
    }

    /// Turning automatic printing on marks the `shown` balloons as seen, so
    /// only balloons that come later print.
    pub async fn set_printer_settings(
        &self,
        settings: &PrinterSettings,
        shown: &[(u32, Option<f64>)],
    ) -> Result<(), sqlx::Error> {
        if settings.auto_print && !self.printer_settings().await?.auto_print {
            self.mark_seen(shown).await?;
        }
        sqlx::query!(
            "UPDATE printer SET address = ?, width_dots = ?, auto_print = ?",
            settings.address,
            settings.width_dots,
            settings.auto_print,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Ticket state of every balloon with a row; the rest are not printed.
    pub async fn tickets(&self) -> Result<HashMap<u32, Ticket>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT balloon_id AS "balloon_id: u32", printed_at, error FROM tickets"#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let ticket = match (row.error, row.printed_at) {
                    (Some(error), _) => Ticket::Failed(error),
                    (None, Some(at)) => Ticket::Printed(hours_minutes(&at)),
                    (None, None) => Ticket::NotPrinted,
                };
                (row.balloon_id, ticket)
            })
            .collect())
    }

    /// The team of each problem's first solve, by problem id.
    pub async fn first_solves(&self) -> Result<HashMap<String, String>, sqlx::Error> {
        let rows = sqlx::query!(r#"SELECT problem_id as "problem_id!", team_id FROM first_solves"#)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| (r.problem_id, r.team_id))
            .collect())
    }

    /// Records `(problem id, team id)` pairs found with `filters` on
    /// `config`'s contest. Keeps the first record of a problem: a first solve
    /// never moves. If a save changed either meanwhile, it cleared the first
    /// solves before these landed: they are forgotten again, and the next
    /// refresh finds them anew.
    pub async fn record_first_solves(
        &self,
        solves: &[(String, String)],
        filters: &GroupFilters,
        config: &Config,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        for (problem_id, team_id) in solves {
            sqlx::query!(
                "INSERT INTO first_solves (problem_id, team_id) VALUES (?, ?) ON CONFLICT DO NOTHING",
                problem_id,
                team_id
            )
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        let same_contest = self
            .domjudge_config()
            .await?
            .is_some_and(|now| now.same_contest(config));
        if !same_contest || self.group_filters().await? != *filters {
            sqlx::query!("DELETE FROM first_solves")
                .execute(&self.pool)
                .await?;
        }
        Ok(())
    }

    /// Forgets what belongs to another contest, told apart by submit time:
    /// DOMjudge reuses balloon ids after a reset. `balloons` holds the id and
    /// submit time of every balloon DOMjudge lists. A ticket without a time
    /// yet gets the listed one.
    pub async fn forget_other_contest(
        &self,
        balloons: &HashMap<u32, f64>,
    ) -> Result<(), sqlx::Error> {
        let rows =
            sqlx::query!(r#"SELECT balloon_id AS "balloon_id: u32", submitted_at FROM tickets"#)
                .fetch_all(&self.pool)
                .await?;
        // One changed time among unchanged ones is no new contest. In a block,
        // because an iterator alive across an await makes the future not `Send`.
        let other_contest = {
            let mut same = rows
                .iter()
                .filter_map(|row| Some(row.submitted_at? == *balloons.get(&row.balloon_id)?))
                .peekable();
            same.peek().is_some() && !same.any(|same| same)
        };

        let mut tx = self.pool.begin().await?;
        for row in &rows {
            match (row.submitted_at, balloons.get(&row.balloon_id)) {
                (None, Some(time)) => {
                    sqlx::query!(
                        "UPDATE tickets SET submitted_at = ? WHERE balloon_id = ?",
                        time,
                        row.balloon_id,
                    )
                    .execute(&mut *tx)
                    .await?;
                }
                (Some(stored), listed) if listed.map_or(other_contest, |&time| time != stored) => {
                    sqlx::query!("DELETE FROM tickets WHERE balloon_id = ?", row.balloon_id)
                        .execute(&mut *tx)
                        .await?;
                }
                _ => {}
            }
        }
        if other_contest {
            sqlx::query!("DELETE FROM first_solves")
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await
    }

    /// Deletes every print job, first solve and ticket without a submit time;
    /// [`Store::forget_other_contest`] recognises the other tickets by itself.
    /// Print job ids keep counting up, so an old cover sheet can't deliver a new job.
    pub async fn clear_contest(&self) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!("DELETE FROM first_solves")
            .execute(&mut *tx)
            .await?;
        sqlx::query!("DELETE FROM tickets WHERE submitted_at IS NULL")
            .execute(&mut *tx)
            .await?;
        sqlx::query!("DELETE FROM print_jobs")
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }

    /// Gives these balloons (id and submit time) a row, and returns the ids
    /// that had none. A row without a time gets it: without one, a later
    /// contest's balloon with that id can't be told apart. Opens a write
    /// transaction only when there is something to write: it runs on every
    /// refresh. Besides new balloons, hidden ones, printed ones and the shown
    /// ones when automatic printing is switched on get a row too.
    pub async fn mark_seen(
        &self,
        balloons: &[(u32, Option<f64>)],
    ) -> Result<Vec<u32>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT balloon_id AS "balloon_id: u32", submitted_at IS NOT NULL AS "timed: bool"
               FROM tickets"#
        )
        .fetch_all(&self.pool)
        .await?;
        let timed: HashMap<u32, bool> = rows.iter().map(|r| (r.balloon_id, r.timed)).collect();
        let stale: Vec<(u32, Option<f64>)> = balloons
            .iter()
            .copied()
            .filter(|(id, time)| timed.get(id).is_none_or(|&timed| !timed && time.is_some()))
            .collect();
        if stale.is_empty() {
            return Ok(Vec::new());
        }
        let mut tx = self.pool.begin().await?;
        let mut new = Vec::new();
        // The insert still decides what is new: another task may have won the race.
        for (id, time) in stale {
            let inserted = sqlx::query!(
                "INSERT INTO tickets (balloon_id, submitted_at) VALUES (?, ?) ON CONFLICT DO NOTHING",
                id,
                time
            )
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if inserted > 0 {
                new.push(id);
            } else {
                sqlx::query!(
                    "UPDATE tickets SET submitted_at = ? WHERE balloon_id = ? AND submitted_at IS NULL",
                    time,
                    id
                )
                .execute(&mut *tx)
                .await?;
            }
        }
        tx.commit().await?;
        Ok(new)
    }

    /// `printed_at` is local time as `YYYY-MM-DD HH:MM:SS`.
    pub async fn record_printed(
        &self,
        balloon_id: u32,
        printed_at: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO tickets (balloon_id, printed_at, error) VALUES (?, ?, NULL)
             ON CONFLICT (balloon_id) DO UPDATE SET printed_at = excluded.printed_at, error = NULL",
            balloon_id,
            printed_at,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Keeps the time of an earlier successful print.
    pub async fn record_failed(&self, balloon_id: u32, error: &str) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "INSERT INTO tickets (balloon_id, error) VALUES (?, ?)
             ON CONFLICT (balloon_id) DO UPDATE SET error = excluded.error",
            balloon_id,
            error,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Whether the webhook registers print jobs.
    pub async fn print_jobs_enabled(&self) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar!(r#"SELECT print_jobs AS "print_jobs: bool" FROM settings"#)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn set_print_jobs_enabled(&self, enabled: bool) -> Result<(), sqlx::Error> {
        sqlx::query!("UPDATE settings SET print_jobs = ?", enabled)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Records a print job and returns its id. `received_at` is local time as
    /// `YYYY-MM-DD HH:MM:SS`.
    pub async fn add_print_job(
        &self,
        team_name: Option<&str>,
        ip: Option<&str>,
        received_at: &str,
    ) -> Result<u32, sqlx::Error> {
        let row = sqlx::query!(
            r#"INSERT INTO print_jobs (team_name, ip, received_at) VALUES (?, ?, ?)
               RETURNING id AS "id: u32""#,
            team_name,
            ip,
            received_at,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(row.id)
    }

    pub async fn print_jobs(&self) -> Result<Vec<PrintJob>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT id AS "id: u32", team_name, ip, received_at,
                      delivered AS "delivered: bool"
               FROM print_jobs ORDER BY id"#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| PrintJob {
                id: row.id,
                team_name: row.team_name,
                ip: row.ip,
                received_at: hours_minutes(&row.received_at),
                done: row.delivered,
            })
            .collect())
    }

    /// `false` if there is no such print job.
    pub async fn set_print_job_delivered(
        &self,
        id: u32,
        delivered: bool,
    ) -> Result<bool, sqlx::Error> {
        let updated = sqlx::query!(
            "UPDATE print_jobs SET delivered = ? WHERE id = ?",
            delivered,
            id
        )
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(updated > 0)
    }

    pub async fn group_filters(&self) -> Result<GroupFilters, sqlx::Error> {
        let mut filters = GroupFilters::default();
        let rows = sqlx::query!("SELECT group_id, filter FROM group_filters")
            .fetch_all(&self.pool)
            .await?;

        for row in rows {
            match row.filter.as_str() {
                HIDDEN => filters.hidden.insert(row.group_id),
                NO_FIRST_SOLVE => filters.no_first_solve.insert(row.group_id),
                other => {
                    eprintln!("ignoring unknown group filter {other:?}");
                    false
                }
            };
        }

        Ok(filters)
    }

    /// Replaces all filters at once, in one transaction. Forgets the first
    /// solves when the filters change: they decide which teams count.
    pub async fn set_group_filters(&self, new_filters: &GroupFilters) -> Result<(), sqlx::Error> {
        let changed = self.group_filters().await? != *new_filters;
        let mut tx = self.pool.begin().await?;

        if changed {
            sqlx::query!("DELETE FROM first_solves")
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query!("DELETE FROM group_filters")
            .execute(&mut *tx)
            .await?;

        let sets = [
            (HIDDEN, &new_filters.hidden),
            (NO_FIRST_SOLVE, &new_filters.no_first_solve),
        ];
        for (filter, group_ids) in sets {
            for group_id in group_ids {
                sqlx::query!(
                    "INSERT INTO group_filters (group_id, filter) VALUES (?, ?)",
                    group_id,
                    filter,
                )
                .execute(&mut *tx)
                .await?;
            }
        }

        tx.commit().await?;
        Ok(())
    }
}

/// "YYYY-MM-DD HH:MM:SS" as "HH:MM".
fn hours_minutes(at: &str) -> String {
    at.get(11..16).unwrap_or(at).to_string()
}
