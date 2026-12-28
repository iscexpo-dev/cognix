use std::borrow::Cow;

use super::{
    WordDb, check_if_token_has_shell_syntax, is_word, natural_language_words_score,
    token_preprocessing, wrapped_in_quotes,
};

#[test]
fn test_is_word_english_db_contains_common_word() {
    assert!(is_word("hello", WordDb::English));
    assert!(is_word("world", WordDb::English));
    assert!(is_word("the", WordDb::English));
}

#[test]
fn test_is_word_english_db_not_contains_random_string() {
    assert!(!is_word("xyzzy", WordDb::English));
    assert!(!is_word("qwerty", WordDb::English));
}

#[test]
fn test_is_word_command_db_contains_command() {
    assert!(is_word("ls", WordDb::Command));
    assert!(is_word("grep", WordDb::Command));
    assert!(is_word("python", WordDb::Command));
}

#[test]
fn test_is_word_command_db_not_contains_english_word() {
    assert!(!is_word("hello", WordDb::Command));
    assert!(!is_word("world", WordDb::Command));
}

#[test]
fn test_is_word_stackoverflow_db() {
    assert!(is_word("stack", WordDb::StackOverflow) || is_word("overflow", WordDb::StackOverflow));
}

#[test]
fn test_natural_language_words_score_plain_english() {
    let words = vec![Cow::from("hello"), Cow::from("world")];
    let score = natural_language_words_score(words, false);
    assert!(score > 0);
}

#[test]
fn test_natural_language_words_score_first_token_command() {
    let words = vec![Cow::from("ls"), Cow::from("-la")];
    let score = natural_language_words_score(words, true);
    assert_eq!(score, 0);
}

#[test]
fn test_natural_language_words_score_empty() {
    let words: Vec<Cow<str>> = vec![];
    let score = natural_language_words_score(words, false);
    assert_eq!(score, 0);
}

#[test]
fn test_check_if_token_has_shell_syntax_dollar() {
    assert!(check_if_token_has_shell_syntax("$HOME"));
    assert!(check_if_token_has_shell_syntax("$USER"));
}

#[test]
fn test_check_if_token_has_shell_syntax_brace() {
    assert!(check_if_token_has_shell_syntax("${VAR}"));
    assert!(check_if_token_has_shell_syntax("{a,b}"));
}

#[test]
fn test_check_if_token_has_shell_syntax_bracket() {
    assert!(check_if_token_has_shell_syntax("[file]"));
    assert!(check_if_token_has_shell_syntax("array[0]"));
}

#[test]
fn test_check_if_token_has_shell_syntax_redirect() {
    assert!(check_if_token_has_shell_syntax(">file"));
    assert!(check_if_token_has_shell_syntax("<input"));
    assert!(check_if_token_has_shell_syntax("cmd|other"));
}

#[test]
fn test_check_if_token_has_shell_syntax_wildcard() {
    assert!(check_if_token_has_shell_syntax("*.rs"));
    assert!(!check_if_token_has_shell_syntax("file?"));
}

#[test]
fn test_check_if_token_has_shell_syntax_tilde() {
    assert!(check_if_token_has_shell_syntax("~/path"));
}

#[test]
fn test_check_if_token_has_shell_syntax_ampersand() {
    assert!(check_if_token_has_shell_syntax("cmd1&cmd2"));
}

#[test]
fn test_check_if_token_has_shell_syntax_paren() {
    assert!(check_if_token_has_shell_syntax("(cmd)"));
    assert!(check_if_token_has_shell_syntax("func()"));
}

#[test]
fn test_check_if_token_has_shell_syntax_pipe() {
    assert!(check_if_token_has_shell_syntax("cmd1|cmd2"));
}

#[test]
fn test_check_if_token_has_shell_syntax_slash() {
    assert!(check_if_token_has_shell_syntax("/usr/bin"));
    assert!(check_if_token_has_shell_syntax("path/to/file"));
}

#[test]
fn test_check_if_token_has_shell_syntax_hyphen() {
    assert!(check_if_token_has_shell_syntax("--flag"));
    assert!(check_if_token_has_shell_syntax("-v"));
}

#[test]
fn test_check_if_token_has_shell_syntax_no_shell_syntax() {
    assert!(!check_if_token_has_shell_syntax("hello"));
    assert!(!check_if_token_has_shell_syntax("world"));
    assert!(!check_if_token_has_shell_syntax("plaintext"));
    assert!(!check_if_token_has_shell_syntax("contains space"));
}

#[test]
fn test_wrapped_in_quotes_double() {
    assert!(wrapped_in_quotes("\"hello\""));
    assert!(wrapped_in_quotes("\"a b c\""));
}

#[test]
fn test_wrapped_in_quotes_single() {
    assert!(wrapped_in_quotes("'hello'"));
    assert!(wrapped_in_quotes("'a b c'"));
}

#[test]
fn test_wrapped_in_quotes_not_quoted() {
    assert!(!wrapped_in_quotes("hello"));
    assert!(!wrapped_in_quotes("\"hello"));
    assert!(!wrapped_in_quotes("hello\""));
    assert!(!wrapped_in_quotes("'hello"));
    assert!(!wrapped_in_quotes("hello'"));
}

#[test]
fn test_token_preprocessing_lowercase() {
    assert_eq!(token_preprocessing("HELLO"), "hello");
    assert_eq!(token_preprocessing("Hello"), "hello");
}

#[test]
fn test_token_preprocessing_contraction_cant() {
    assert_eq!(token_preprocessing("can't"), "can");
}

#[test]
fn test_token_preprocessing_contraction_hes() {
    assert_eq!(token_preprocessing("he's"), "he");
}

#[test]
fn test_token_preprocessing_contraction_mustnt() {
    assert_eq!(token_preprocessing("mustn't"), "must");
}

#[test]
fn test_token_preprocessing_contraction_re() {
    assert_eq!(token_preprocessing("we're"), "we");
}

#[test]
fn test_token_preprocessing_contraction_ve() {
    assert_eq!(token_preprocessing("they've"), "they");
}

#[test]
fn test_token_preprocessing_contraction_ll() {
    assert_eq!(token_preprocessing("we'll"), "we");
}

#[test]
fn test_token_preprocessing_no_contraction() {
    assert_eq!(token_preprocessing("hello"), "hello");
    assert_eq!(token_preprocessing("world"), "world");
}
