use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use lesson06_exercises::{CaseMode, MatchLine, SearchConfig, SearchError, run_on_file, search};

fn s(vals: &[&str]) -> Vec<String> {
    vals.iter().map(|v| (*v).to_string()).collect()
}

#[test]
fn test_parse_valid_configs() {
    let cfg = SearchConfig::parse(&s(&["minigrep", "rust", "notes.txt"])).expect("valid");
    assert_eq!(cfg.query, "rust");
    assert_eq!(cfg.file_path, "notes.txt");
    assert_eq!(cfg.case_mode, CaseMode::Sensitive);

    let cfg_i = SearchConfig::parse(&s(&["minigrep", "-i", "Rust", "notes.txt"])).expect("valid");
    assert_eq!(cfg_i.query, "Rust");
    assert_eq!(cfg_i.file_path, "notes.txt");
    assert_eq!(cfg_i.case_mode, CaseMode::Insensitive);

    let cfg_flag_end =
        SearchConfig::parse(&s(&["minigrep", "Rust", "notes.txt", "--ignore-case"]))
            .expect("valid");
    assert_eq!(cfg_flag_end.case_mode, CaseMode::Insensitive);
}

#[test]
fn test_parse_invalid_configs() {
    assert!(matches!(
        SearchConfig::parse(&s(&["minigrep"])),
        Err(SearchError::InvalidArgs(_))
    ));
    assert!(matches!(
        SearchConfig::parse(&s(&["minigrep", "only_query"])),
        Err(SearchError::InvalidArgs(_))
    ));
    assert!(matches!(
        SearchConfig::parse(&s(&["minigrep", "a", "b", "extra"])),
        Err(SearchError::InvalidArgs(_))
    ));
    assert_eq!(
        SearchConfig::parse(&s(&["minigrep", "", "file.txt"])),
        Err(SearchError::EmptyQuery)
    );
}

#[test]
fn test_search_case_sensitive_and_insensitive() {
    let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me in RUST 2024.";

    let sensitive = search("Rust", contents, CaseMode::Sensitive);
    assert_eq!(
        sensitive,
        vec![MatchLine {
            line_number: 1,
            text: "Rust:",
        }]
    );

    let insensitive = search("rust", contents, CaseMode::Insensitive);
    assert_eq!(
        insensitive,
        vec![
            MatchLine {
                line_number: 1,
                text: "Rust:",
            },
            MatchLine {
                line_number: 4,
                text: "Trust me in RUST 2024.",
            },
        ]
    );
}

#[test]
fn test_run_on_file_and_io_error() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_nanos();
    let tmp_path = std::env::temp_dir().join(format!("minigrep_test_{nanos}.txt"));
    fs::write(&tmp_path, "alpha\nBeta Rust\ngamma\n").expect("write temp file");

    let cfg = SearchConfig {
        query: String::from("rust"),
        file_path: tmp_path.to_string_lossy().into_owned(),
        case_mode: CaseMode::Insensitive,
    };
    let out = run_on_file(&cfg).expect("should succeed");
    assert_eq!(out, vec![String::from("2: Beta Rust")]);

    let _ = fs::remove_file(&tmp_path);

    let missing_cfg = SearchConfig {
        query: String::from("rust"),
        file_path: String::from("/nonexistent/path/for/minigrep_test.txt"),
        case_mode: CaseMode::Sensitive,
    };
    assert!(matches!(run_on_file(&missing_cfg), Err(SearchError::Io(_))));
}
