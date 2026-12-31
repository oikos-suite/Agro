//! The list of problems. Every read goes to the newest finished list, so a check that is writing
//! the next one, or that was stopped halfway, never shows.

use crate::db::cached::CachedStatements;
use crate::db::Db;
use crate::edit::{FileEdit, Finding, Found};
use crate::lock::LockExt;
use rusqlite::{params, types::Type, Error, OptionalExtension, Result, Row};

/// The check whose list is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct TidyScan {
    /// Unix seconds.
    pub finished_at: i64,
    pub files: u64,
    pub writable: bool,
}

pub struct KindCount {
    pub kind: String,
    pub count: u64,
    pub fixable: u64,
}

const CURRENT: &str = "run = (SELECT run FROM tidy_scan WHERE id = 1)";

fn parsed<T: serde::de::DeserializeOwned>(row: &Row<'_>, column: usize) -> Result<T> {
    let json: String = row.get(column)?;
    serde_json::from_str(&json)
        .map_err(|e| Error::FromSqlConversionFailure(column, Type::Text, e.into()))
}

impl Db {
    pub fn tidy_scan(&self) -> Result<Option<TidyScan>> {
        self.read()
            .query_row_cached(
                "SELECT finished_at, files, writable FROM tidy_scan WHERE id = 1",
                [],
                |row| {
                    Ok(TidyScan {
                        finished_at: row.get(0)?,
                        files: row.get::<_, i64>(1)? as u64,
                        writable: row.get(2)?,
                    })
                },
            )
            .optional()
    }

    /// Opens a new list beside the one shown, clearing what an unfinished one left.
    pub fn begin_tidy_run(&self) -> Result<i64> {
        let conn = self.conn.lock_recover();
        conn.execute_cached(
            "DELETE FROM tidy_findings WHERE run NOT IN (SELECT run FROM tidy_scan)",
            [],
        )?;
        conn.query_row_cached(
            "SELECT COALESCE(MAX(run), 0) + 1 FROM tidy_scan",
            [],
            |row| row.get(0),
        )
    }

    pub fn add_tidy_findings(&self, run: i64, found: &[Found]) -> Result<()> {
        let json = |e: serde_json::Error| Error::ToSqlConversionFailure(e.into());
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        for Found { finding, edits } in found {
            let fix = match edits.is_empty() {
                true => None,
                false => Some(serde_json::to_string(edits).map_err(json)?),
            };
            tx.prepare_cached(
                "INSERT INTO tidy_findings (run, id, kind, fixable, finding_json, fix_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?
            .execute(params![
                run,
                finding.id,
                finding.kind.as_str(),
                fix.is_some(),
                serde_json::to_string(finding).map_err(json)?,
                fix
            ])?;
        }
        tx.commit()
    }

    /// Shows the list written as `run` from now on, and forgets the one before it.
    pub fn finish_tidy_run(&self, run: i64, scan: &TidyScan) -> Result<()> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        tx.execute_cached(
            "INSERT OR REPLACE INTO tidy_scan (id, run, finished_at, files, writable)
             VALUES (1, ?1, ?2, ?3, ?4)",
            params![run, scan.finished_at, scan.files as i64, scan.writable],
        )?;
        tx.execute_cached("DELETE FROM tidy_findings WHERE run <> ?1", params![run])?;
        tx.commit()
    }

    pub fn tidy_counts(&self) -> Result<Vec<KindCount>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT kind, COUNT(*), SUM(fixable) FROM tidy_findings WHERE {CURRENT} GROUP BY kind"
        ))?;
        let rows = stmt.query_map([], |row| {
            Ok(KindCount {
                kind: row.get(0)?,
                count: row.get::<_, i64>(1)? as u64,
                fixable: row.get::<_, i64>(2)? as u64,
            })
        })?;
        rows.collect()
    }

    /// One page of a kind, the problems with a suggested fix first.
    pub fn tidy_findings(&self, kind: &str, offset: u32, limit: u32) -> Result<Vec<Finding>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT finding_json FROM tidy_findings WHERE {CURRENT} AND kind = ?1
             ORDER BY fixable DESC, seq LIMIT ?2 OFFSET ?3"
        ))?;
        let rows = stmt.query_map(params![kind, limit, offset], |row| parsed(row, 0))?;
        rows.collect()
    }

    /// The ids of a kind's problems that have a suggested fix.
    pub fn tidy_fixable_ids(&self, kind: &str) -> Result<Vec<String>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT id FROM tidy_findings WHERE {CURRENT} AND kind = ?1 AND fixable = 1 ORDER BY seq"
        ))?;
        let rows = stmt.query_map(params![kind], |row| row.get(0))?;
        rows.collect()
    }

    /// The edits a problem's fix is made of. `None` once the problem is no longer in the list.
    pub fn tidy_fix(&self, id: &str) -> Result<Option<Vec<FileEdit>>> {
        self.read()
            .prepare_cached(&format!(
                "SELECT fix_json FROM tidy_findings
                 WHERE {CURRENT} AND id = ?1 AND fix_json IS NOT NULL"
            ))?
            .query_row(params![id], |row| parsed(row, 0))
            .optional()
    }
}
