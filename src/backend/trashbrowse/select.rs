//! Identity-checked bulk and range selections share the disk-backed manifest.
use super::*;

impl Session {
    pub(super) fn select(&mut self, line: &str) -> Result<String, String> {
        if self.confirmation.is_some() { return Err("Finish or cancel the Trash confirmation before selecting items.".into()); }
        self.selection = None;
        let range = match (field_usize(line, "rangeStart"), field_usize(line, "rangeEnd")) {
            (Some(start), Some(end)) => {
                let matches = |index, key| self.items.get(index).is_some_and(|item: &Item| {
                    field_str(line, key).as_deref() == Some(item.uri.as_str())
                });
                if start > end || !matches(start, "startUri") || !matches(end, "endUri")
                    || !same_items(&list()?, &self.items) {
                    return Err("Trash changed while selecting its contents; select again.".into());
                }
                start..end + 1
            }
            (None, None) => { self.items = list()?; 0..self.items.len() }
            _ => return Err("A Trash range needs both endpoints.".into()),
        };
        let count = range.len();
        let mut records = Manifest::new(&self.scratch)?;
        for item in &self.items[range] {
            self.cancellation.check()?;
            let current = detail(item)?;
            if current.identity.is_empty() || current.backing.is_none() {
                return Err(indistinct(true).into());
            }
            records.append(row(&current).as_bytes())?;
        }
        if !same_items(&list()?, &self.items) { return Err("Trash changed while selecting its contents; select again.".into()); }
        let mut offset = 0;
        while let Some(bytes) = records.records().next(&mut offset)? {
            self.cancellation.check()?;
            let text = record_text(bytes)?;
            require_selected_identity(&detail(&record_item(&text)?)?, &field_str(&text, "identity").unwrap_or_default())?;
        }
        self.next_token += 1;
        self.selection = Some(Selection { token: self.next_token, items: records });
        Ok(format!(r#""selectionToken":{},"selectionCount":{}"#, self.next_token, count))
    }
}
