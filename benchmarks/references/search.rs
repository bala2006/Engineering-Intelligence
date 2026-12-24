#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token(u64);

#[derive(Debug, Default)]
pub struct Search {
    issued: u64,
    active: Option<Token>,
    pub loading: bool,
    pub rows: Vec<i64>,
    pub error: Option<String>,
}

impl Search {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self, _query: &str) -> Token {
        self.issued += 1;
        let token = Token(self.issued);
        self.active = Some(token.clone());
        self.loading = true;
        self.error = None;
        token
    }

    pub fn finish(&mut self, token: &Token, rows: Vec<i64>, error: Option<String>) {
        if self.active.as_ref() != Some(token) {
            return;
        }
        self.active = None;
        self.loading = false;
        if error.is_none() {
            self.rows = rows;
        }
        self.error = error;
    }
}
