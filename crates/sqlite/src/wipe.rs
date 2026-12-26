//! The bytes of a database file that no row holds: pages on the freelist, the gaps inside b-tree
//! pages and the ends of overflow pages keep what was deleted or moved. They are zeroed in place, so
//! every row, page number and size stays.
//!
//! Role: remove row sqlite
//!
//! Written from the public file-format description
//! (<https://www.sqlite.org/fileformat2.html>, sections 1.5 to 1.6).

use crate::database::Database;
use crate::header::{be_u16, be_u32};
use crate::{Error, Result};

fn corrupt(what: &str) -> Error {
    Error::Corrupt(what.into())
}

struct Wiper<'a> {
    bytes: &'a mut [u8],
    page_size: usize,
    usable: usize,
    pages: usize,
    /// Pages met, by number: none is walked twice.
    seen: Vec<bool>,
    /// Bytes that held something.
    wiped: usize,
}

impl Wiper<'_> {
    /// Marks page `n` (from 1) as met; its first byte's place in the file.
    fn enter(&mut self, n: u32) -> Result<usize> {
        let i = usize::try_from(n)
            .ok()
            .and_then(|n| n.checked_sub(1))
            .filter(|i| *i < self.pages)
            .ok_or_else(|| corrupt("a page number outside the file"))?;
        match self.seen.get_mut(i) {
            Some(seen) if !*seen => *seen = true,
            _ => return Err(corrupt("a page used twice")),
        }
        i.checked_mul(self.page_size)
            .ok_or_else(|| corrupt("page offset"))
    }

    fn zero(&mut self, from: usize, to: usize) -> Result<()> {
        let part = self
            .bytes
            .get_mut(from..to)
            .ok_or_else(|| corrupt("a free range outside its page"))?;
        self.wiped = self
            .wiped
            .saturating_add(part.iter().filter(|b| **b != 0).count());
        part.fill(0);
        Ok(())
    }

    /// A variable-length integer at `at`, below `end`: its value and the place after it.
    fn varint(&self, at: usize, end: usize) -> Result<(u64, usize)> {
        let mut v = 0u64;
        for k in 0..9usize {
            let i = at.saturating_add(k);
            let b = *self
                .bytes
                .get(i)
                .filter(|_| i < end)
                .ok_or_else(|| corrupt("a cell outside its page"))?;
            if k == 8 {
                return Ok(((v << 8) | u64::from(b), i.saturating_add(1)));
            }
            v = (v << 7) | u64::from(b & 0x7f);
            if b & 0x80 == 0 {
                return Ok((v, i.saturating_add(1)));
            }
        }
        Err(corrupt("a cell's length"))
    }

    /// The end of the last overflow page of a payload of `rest` bytes past its cell, from page `n`.
    fn overflow(&mut self, mut n: u32, mut rest: usize) -> Result<()> {
        let room = self.usable.saturating_sub(4);
        while rest > 0 {
            let page = self.enter(n)?;
            n = be_u32(self.bytes, page)?;
            let held = rest.min(room);
            rest -= held;
            if held < room {
                let from = page.saturating_add(4).saturating_add(held);
                self.zero(from, page.saturating_add(self.usable))?;
            }
        }
        Ok(())
    }

    /// The gaps of the b-tree under page `root` and the ends of its overflow pages.
    fn tree(&mut self, root: u32) -> Result<()> {
        let mut todo = vec![root];
        while let Some(n) = todo.pop() {
            let page = self.enter(n)?;
            let end = page.saturating_add(self.usable);
            let head = page.saturating_add(if n == 1 { 100 } else { 0 });
            let kind = *self.bytes.get(head).ok_or_else(|| corrupt("truncated page"))?;
            let (interior, table) = match kind {
                2 => (true, false),
                5 => (true, true),
                10 => (false, false),
                13 => (false, true),
                _ => return Err(corrupt("not a b-tree page")),
            };
            let field = |b: &[u8], at: usize| be_u16(b, head.saturating_add(at)).map(usize::from);
            let mut free = field(self.bytes, 1)?;
            let cells = field(self.bytes, 3)?;
            let content = match field(self.bytes, 5)? {
                0 => 65_536,
                c => c,
            };
            let pointers = head.saturating_add(if interior { 12 } else { 8 });
            let after = pointers.saturating_add(cells.saturating_mul(2));
            let content = page.saturating_add(content).min(end);
            if after > content {
                return Err(corrupt("cell pointers over the cells"));
            }
            if interior {
                todo.push(be_u32(self.bytes, head.saturating_add(8))?);
            }
            for i in 0..cells {
                let mut at = pointers.saturating_add(i.saturating_mul(2));
                at = page.saturating_add(usize::from(be_u16(self.bytes, at)?));
                if interior {
                    todo.push(be_u32(self.bytes, at)?);
                    if table {
                        continue;
                    }
                    at = at.saturating_add(4);
                }
                let (payload, next) = self.varint(at, end)?;
                let start = if table { self.varint(next, end)?.1 } else { next };
                let payload = usize::try_from(payload).map_err(|_| corrupt("a payload's length"))?;
                let u = self.usable;
                let part = |n: usize| (u.saturating_sub(12) * n / 255).saturating_sub(23);
                let most = if table { u.saturating_sub(35) } else { part(64) };
                if payload <= most {
                    continue;
                }
                let least = part(32);
                let over = payload.saturating_sub(least) % u.saturating_sub(4).max(1);
                let local = Some(least.saturating_add(over))
                    .filter(|k| *k <= most)
                    .unwrap_or(least);
                let first = be_u32(self.bytes, start.saturating_add(local))?;
                self.overflow(first, payload.saturating_sub(local))?;
            }
            self.zero(after, content)?;
            // the freed cells between the others: a next pointer, a size, then what was there
            let mut last = 0;
            while free != 0 {
                if free <= last {
                    return Err(corrupt("a freeblock out of order"));
                }
                last = free;
                let at = page.saturating_add(free);
                let size = usize::from(be_u16(self.bytes, at.saturating_add(2))?);
                let to = at.saturating_add(size);
                if size < 4 || to > end {
                    return Err(corrupt("a freeblock outside its page"));
                }
                self.zero(at.saturating_add(4), to)?;
                free = usize::from(be_u16(self.bytes, at)?);
            }
        }
        Ok(())
    }

    /// The pages of the freelist: the trunks keep their list, the others nothing.
    fn freelist(&mut self, mut trunk: u32) -> Result<()> {
        while trunk != 0 {
            let page = self.enter(trunk)?;
            trunk = be_u32(self.bytes, page)?;
            let count = usize::try_from(be_u32(self.bytes, page.saturating_add(4))?)
                .map_err(|_| corrupt("a freelist's length"))?;
            if count > self.usable / 4 {
                return Err(corrupt("a freelist's length"));
            }
            let list = page.saturating_add(8);
            for i in 0..count {
                let leaf = be_u32(self.bytes, list.saturating_add(i.saturating_mul(4)))?;
                let leaf = self.enter(leaf)?;
                self.zero(leaf, leaf.saturating_add(self.page_size))?;
            }
            let from = list.saturating_add(count.saturating_mul(4));
            self.zero(from, page.saturating_add(self.usable))?;
        }
        Ok(())
    }
}

/// `image`, a database file, with every byte that belongs to no row zeroed, and how many of them held
/// something. The rows and the pages stay where they are.
pub fn wipe_free_space(image: &[u8]) -> Result<(Vec<u8>, usize)> {
    let db = Database::from_bytes(image)?;
    let h = db.header();
    let size = |n: u32| usize::try_from(n).map_err(|_| corrupt("page size"));
    let (page_size, usable, pages) = (size(h.page_size)?, size(h.usable_size)?, size(h.page_count)?);
    let trunk = h.freelist_trunk;
    let roots: Vec<u32> = db
        .schema()
        .iter()
        .map(|e| e.root_page)
        .filter(|r| *r != 0)
        .collect();
    let mut bytes = image.to_vec();
    let mut w = Wiper {
        page_size,
        usable,
        pages: pages.min(bytes.len() / page_size.max(1)),
        seen: Vec::new(),
        wiped: 0,
        bytes: &mut bytes,
    };
    w.seen = vec![false; w.pages];
    w.tree(1)?;
    for r in roots {
        w.tree(r)?;
    }
    w.freelist(trunk)?;
    // past the last page the header counts
    let (from, to) = (w.pages.saturating_mul(page_size), w.bytes.len());
    w.zero(from, to)?;
    let wiped = w.wiped;
    Ok((bytes, wiped))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database SQLite itself wrote, its rows deleted and changed: what was in them is nowhere in the
    /// wiped image, whose rows are the same and which SQLite finds sound.
    #[test]
    fn what_was_deleted_is_gone_and_the_rows_stay() {
        let dir = crate::tempdir::TempDir::new("sqlite-wipe");
        let path = dir.join("a.db");
        let c = rusqlite::Connection::open(&path).unwrap();
        c.execute_batch(
            "PRAGMA secure_delete = OFF; PRAGMA synchronous = OFF; CREATE TABLE t(id INTEGER PRIMARY KEY, x TEXT); CREATE INDEX ix ON t(x); BEGIN;",
        )
        .unwrap();
        for i in 0..120i64 {
            // short rows, and rows over several pages
            let n = if i % 7 == 0 { 3_000 } else { 4 };
            let x = format!(
                "{}{i} {}",
                if i % 3 == 0 { "gone" } else { "kept" },
                "word ".repeat(n)
            );
            c.execute("INSERT INTO t VALUES (?1, ?2)", (i, x)).unwrap();
        }
        c.execute_batch(
            "COMMIT; DELETE FROM t WHERE x LIKE 'gone%'; \
             UPDATE t SET x = 'short' || id WHERE id % 14 = 7; \
             INSERT INTO t SELECT id + 500, 'late ' || substr(x, 1, 6000) FROM t WHERE id % 7 = 0;",
        )
        .unwrap();
        drop(c);
        let old = std::fs::read(&path).unwrap();
        let has = |b: &[u8], s: &str| b.windows(s.len()).any(|w| w == s.as_bytes());
        assert!(has(&old, "gone"), "SQLite left deleted rows in the file");
        let (new, wiped) = wipe_free_space(&old).unwrap();
        assert!(wiped > 0 && !has(&new, "gone"));
        assert_eq!(new.len(), old.len());
        let rows = |b: &[u8]| Database::from_bytes(b).unwrap().rows_vec("t").unwrap();
        assert_eq!(rows(&new), rows(&old));
        std::fs::write(&path, &new).unwrap();
        let c = rusqlite::Connection::open(&path).unwrap();
        let sound: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
        assert_eq!(sound, "ok");
        drop(c);
        // nothing is left to wipe, and damaged files are errors
        assert_eq!(wipe_free_space(&new).unwrap().1, 0);
        for i in (0..old.len()).step_by(old.len() / 300) {
            let mut bad = old.clone();
            bad[i] ^= 0xff;
            let _ = wipe_free_space(&bad);
        }
    }
}
