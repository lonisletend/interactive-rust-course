use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseMode {
    Sensitive,
    Insensitive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchConfig {
    pub query: String,
    pub file_path: String,
    pub case_mode: CaseMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchLine<'a> {
    pub line_number: usize,
    pub text: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SearchError {
    InvalidArgs(String),
    EmptyQuery,
    Io(String),
}

impl SearchConfig {
    pub fn parse(args: &[String]) -> Result<Self, SearchError> {
        let mut case_mode = CaseMode::Sensitive;
        let mut positional = Vec::new();

        for arg in args.iter().skip(1) {
            match arg.as_str() {
                "-i" | "--ignore-case" => case_mode = CaseMode::Insensitive,
                _ => positional.push(arg.as_str()),
            }
        }

        if positional.len() != 2 {
            return Err(SearchError::InvalidArgs(format!(
                "期望 2 个位置参数 <query> <file_path>，实际收到 {} 个",
                positional.len()
            )));
        }

        let query = positional[0];
        let file_path = positional[1];
        if query.is_empty() {
            return Err(SearchError::EmptyQuery);
        }

        Ok(Self {
            query: query.to_string(),
            file_path: file_path.to_string(),
            case_mode,
        })
    }
}

pub fn search<'a>(query: &str, contents: &'a str, mode: CaseMode) -> Vec<MatchLine<'a>> {
    let lowered_query = match mode {
        CaseMode::Sensitive => None,
        CaseMode::Insensitive => Some(query.to_lowercase()),
    };

    let mut matches = Vec::new();
    for (idx, line) in contents.lines().enumerate() {
        let matched = match &lowered_query {
            None => line.contains(query),
            Some(q) => line.to_lowercase().contains(q),
        };
        if matched {
            matches.push(MatchLine {
                line_number: idx + 1,
                text: line,
            });
        }
    }
    matches
}

pub fn run_on_file(config: &SearchConfig) -> Result<Vec<String>, SearchError> {
    let contents = fs::read_to_string(&config.file_path)
        .map_err(|err| SearchError::Io(err.to_string()))?;

    let results = search(&config.query, &contents, config.case_mode)
        .into_iter()
        .map(|m| format!("{}: {}", m.line_number, m.text))
        .collect();

    Ok(results)
}
