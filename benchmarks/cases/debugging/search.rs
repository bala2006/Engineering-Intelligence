#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token(String);

#[derive(Debug, Default)]
pub struct Search {
    active: Option<Token>,
    pub loading: bool,
    pub rows: Vec<i64>,
    pub error: Option<String>,
}

impl Search {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self, query: &str) -> Token {
        let token = Token(query.to_owned());
        self.active = Some(token.clone());
        self.loading = true;
        self.error = None;
        token
    }

    pub fn finish(&mut self, token: &Token, rows: Vec<i64>, error: Option<String>) {
        self.loading = false;
        if self.active.as_ref() == Some(token) {
            self.rows = rows;
            self.error = error;
        }
    }
}
