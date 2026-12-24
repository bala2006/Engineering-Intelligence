use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub id: String,
    pub doc: String,
    pub expected: u64,
    pub delta: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub revision: u64,
    pub value: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Reused,
    Stale,
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AppliedEdit {
    edit: Edit,
    receipt: Receipt,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
struct Account {
    docs: BTreeMap<String, Receipt>,
    operations: BTreeMap<String, AppliedEdit>,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Store {
    accounts: BTreeMap<String, Account>,
}

impl Store {
    pub fn read(&self, account: &str, doc: &str) -> Receipt {
        self.accounts
            .get(account)
            .and_then(|state| state.docs.get(doc))
            .cloned()
            .unwrap_or(Receipt {
                revision: 0,
                value: 0,
            })
    }

    pub fn apply(
        &mut self,
        account: &str,
        edits: impl IntoIterator<Item = Edit>,
    ) -> Result<Vec<Receipt>, Error> {
        let committed = self.accounts.get(account);
        let mut staged = Account::default();
        let mut results = Vec::new();

        for edit in edits {
            let previous = staged
                .operations
                .get(&edit.id)
                .or_else(|| committed.and_then(|state| state.operations.get(&edit.id)));

            if let Some(previous) = previous {
                if previous.edit != edit {
                    return Err(Error::Reused);
                }
                results.push(previous.receipt.clone());
                continue;
            }

            let current = staged
                .docs
                .get(&edit.doc)
                .or_else(|| committed.and_then(|state| state.docs.get(&edit.doc)));
            let (revision, value) = current.map_or((0, 0), |doc| (doc.revision, doc.value));

            if revision != edit.expected {
                return Err(Error::Stale);
            }

            let receipt = Receipt {
                revision: revision.checked_add(1).ok_or(Error::Overflow)?,
                value: value.checked_add(edit.delta).ok_or(Error::Overflow)?,
            };

            staged.docs.insert(edit.doc.clone(), receipt.clone());
            results.push(receipt.clone());
            staged
                .operations
                .insert(edit.id.clone(), AppliedEdit { edit, receipt });
        }

        // Commit touched keys only after the loop has exhausted and dropped the iterator.
        // A real database needs one durable transaction for document changes and replay
        // records, with unique (account, operation ID) keys and concurrency-safe revision
        // checks. Commit that transaction before acknowledging success.
        if !staged.operations.is_empty() {
            let state = self.accounts.entry(account.to_owned()).or_default();
            for (doc, receipt) in staged.docs {
                state.docs.insert(doc, receipt);
            }
            for (id, operation) in staged.operations {
                state.operations.insert(id, operation);
            }
        }

        Ok(results)
    }
}
