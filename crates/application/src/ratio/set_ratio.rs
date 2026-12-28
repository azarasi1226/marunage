use crate::{Error, Kind, Ledger, Result, text::half_width};

impl Ledger {
    /// `percent` は仕事で使う割合。`35`、`33.3%` を読む。100なら按分しない
    pub fn set_ratio(&mut self, year: u16, account_id: i64, percent: &str) -> Result<()> {
        let account = self.repo.accounts()?.into_iter().find(|a| a.id == account_id).ok_or(Error::UnknownAccount)?;
        if account.kind != Kind::Expense {
            return Err(Error::NotExpense);
        }
        self.repo.set_ratio(year, (account_id, parse_percent(percent)?))
    }
}

fn parse_percent(s: &str) -> Result<u16> {
    let s = half_width(s);
    let s = s.trim_end_matches('%').trim();
    let (whole, part) = s.split_once('.').unwrap_or((s, "0"));
    let digits = |t: &str, max: usize| !t.is_empty() && t.len() <= max && t.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole, 3) || !digits(part, 2) {
        return Err(Error::BadPercent);
    }
    let read = |t: &str| t.parse::<u16>().map_err(|_| Error::BadPercent);
    // 100以下を確かめてから掛ける
    let bp = u32::from(read(whole)?) * 100 + u32::from(read(&format!("{part:0<2}"))?);
    u16::try_from(bp).ok().filter(|n| *n <= 10_000).ok_or(Error::BadPercent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_percent() {
        for (s, bp) in [("35", 3500), ("35%", 3500), ("33.3", 3330), ("33.33%", 3333), ("０", 0), ("100", 10_000)] {
            assert_eq!(parse_percent(s).unwrap(), bp, "{s}");
        }
        for s in ["", "%", "101", "100.01", "-5", "3.333", "a", "1.", "999"] {
            assert!(parse_percent(s).is_err(), "{s}");
        }
    }
}
