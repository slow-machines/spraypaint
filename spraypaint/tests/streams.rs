//! `Stream` names a destination, and `color_level` answers for each one.

use std::fmt::Debug;
use std::hash::Hash;

use spraypaint::{Stream, color_level};

fn assert_value_type<T: Debug + Clone + Copy + PartialEq + Eq + Hash>() {}

#[test]
fn stream_is_a_plain_value_type() {
    assert_value_type::<Stream>();
    assert_ne!(Stream::Stdout, Stream::Stderr);
}

#[test]
fn a_streams_level_does_not_change_between_calls() {
    for stream in [Stream::Stdout, Stream::Stderr] {
        assert_eq!(color_level(stream), color_level(stream));
    }
}
