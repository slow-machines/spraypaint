//! Suggestions: the style token nearest to an unknown one.

use crate::parser::suggest::{distance, nearest};

#[test]
fn distance_counts_single_character_edits() {
    assert_eq!(distance("bold", "bold"), 0);
    assert_eq!(distance("bol", "bold"), 1);
    assert_eq!(distance("boldd", "bold"), 1);
    assert_eq!(distance("bald", "bold"), 1);
    assert_eq!(distance("", "dim"), 3);
    assert_eq!(distance("red", "blue"), 4);
}

#[test]
fn swapping_two_neighbours_is_one_edit() {
    assert_eq!(distance("blod", "bold"), 1);
    assert_eq!(distance("magneta", "magenta"), 1);
    assert_eq!(distance("ab", "ba"), 1);
}

#[test]
fn the_nearest_token_is_suggested_for_a_small_slip() {
    assert_eq!(nearest("blod"), Some("bold"));
    assert_eq!(nearest("Red"), Some("red"));
    assert_eq!(nearest("yelow"), Some("yellow"));
    assert_eq!(nearest("on_rde"), Some("on_red"));
    assert_eq!(nearest("underlined"), Some("underline"));
    assert_eq!(nearest("bright_gren"), Some("bright_green"));
}

#[test]
fn a_word_far_from_every_token_gets_no_suggestion() {
    for word in ["wibble", "name", "x", "grey", "count", ""] {
        assert_eq!(nearest(word), None, "{word}");
    }
}
