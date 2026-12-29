//! Identity-checked bulk and range selections share the disk-backed manifest.
use super::*;
use flea::jsondoc::Json;

impl Session {
    pub(super) fn select(&mut self, line: &str) -> Result<String, String> {
        if self.confirmation.is_some() { return Err("Finish or cancel the Trash confirmation before selecting items.".into()); }
        self.selection = None;
        let request = flea::jsondoc::parse(line).map_err(|_| "Invalid Trash selection request.")?;
        let range = match (request.get("rangeStart"), request.get("rangeEnd")) {
            (None, None) => {
                self.items = list()?;
                0..self.items.len()
            }
            (Some(Json::Num(start)), Some(Json::Num(end))) => {
                let (Ok(start), Ok(end)) = (start.parse::<usize>(), end.parse::<usize>()) else {
                    return Err("A Trash range needs two valid row indices.".into());
                };
                let matches = |index: usize, key| {
                    self.items.get(index).is_some_and(|item| {
                        request.get(key).and_then(Json::as_str) == Some(item.uri.as_str())
                    })
                };
                if start > end || !matches(start, "startUri") || !matches(end, "endUri")
                    || !same_items(&list()?, &self.items)
                {
                    return Err("Trash changed while selecting its contents; select again.".into());
                }
                start..end + 1
            }
            _ => return Err("A Trash range needs two valid row indices.".into()),
        };
        let count = range.len();
        let mut records = Manifest::new(&self.scratch)?;
        for current in details::each(&self.items[range]) {
            self.cancellation.check()?;
            let current = current?;
            if current.identity.is_empty() || current.backing.is_none() {
                return Err(indistinct(true).into());
            }
            records.append(row(&current).as_bytes())?;
        }
        if !same_items(&list()?, &self.items) { return Err("Trash changed while selecting its contents; select again.".into()); }
        let mut offset = 0;
        loop {
            let batch = details::records(&records, &mut offset)?;
            if batch.is_empty() { break; }
            let names = batch.iter().map(|text| record_item(text)).collect::<Result<Vec<_>, _>>()?;
            for (text, current) in batch.iter().zip(details::each(&names)) {
                self.cancellation.check()?;
                require_selected_identity(&current?, &field_str(text, "identity").unwrap_or_default())?;
            }
        }
        self.next_token += 1;
        self.selection = Some(Selection { token: self.next_token, items: records });
        Ok(format!(r#""selectionToken":{},"selectionCount":{}"#, self.next_token, count))
    }
}
