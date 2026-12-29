//! `#[derive(Highlighter)]` and `highlight_candidate`
#![cfg(feature = "derive")]

use std::borrow::Cow;

use rustyline::completion::{Candidate, Completer, Pair};
use rustyline::highlight::{Highlighter, MatchingBracketHighlighter};
use rustyline::{Completer, CompletionType, Highlighter};

struct Commands;

impl Completer for Commands {
    type Candidate = Pair;
}

impl Highlighter for Commands {
    fn highlight_candidate<'c>(&self, candidate: &'c Pair, _: CompletionType) -> Cow<'c, str> {
        Cow::Owned(format!("{}={}", candidate.display, candidate.replacement))
    }
}

fn pair() -> Pair {
    Pair {
        display: "label".into(),
        replacement: "value".into(),
    }
}

#[test]
fn same_completer_and_highlighter_field() {
    #[derive(Completer, Highlighter)]
    struct Helper {
        #[rustyline(Completer)]
        #[rustyline(Highlighter)]
        commands: Commands,
    }

    let helper = Helper { commands: Commands };
    let pair = pair();
    let highlighted = helper.highlight_candidate(&pair, CompletionType::List);
    assert_eq!(highlighted, "label=value");
}

#[test]
fn same_generic_completer_and_highlighter_field() {
    #[derive(Completer, Highlighter)]
    struct Helper<T: Completer + Highlighter>(
        #[rustyline(Completer)]
        #[rustyline(Highlighter)]
        T,
    );

    let helper = Helper(Commands);
    let pair = pair();
    let highlighted = helper.highlight_candidate(&pair, CompletionType::List);
    assert_eq!(highlighted, "label=value");
}

#[test]
fn distinct_completer_and_highlighter_fields() {
    #[derive(Completer, Highlighter)]
    struct Helper {
        #[rustyline(Completer)]
        commands: Commands,
        #[rustyline(Highlighter)]
        brackets: MatchingBracketHighlighter,
    }

    let helper = Helper {
        commands: Commands,
        brackets: MatchingBracketHighlighter::new(),
    };
    let pair = pair();
    let highlighted = helper.highlight_candidate(&pair, CompletionType::List);
    assert_eq!(highlighted, pair.display());
}
