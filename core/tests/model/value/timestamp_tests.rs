// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use sentinel4rust::model::value::timestamp::Timestamp;
use std::time::Duration;

#[test]
fn parse_a_day_past_the_end_of_its_month_returns_none() {
    // Arrange
    let texts = [
        "2026-02-31T00:00:00Z",
        "2026-04-31T00:00:00Z",
        "2026-11-31T00:00:00Z",
        "2026-02-29T00:00:00Z",
        "2100-02-29T00:00:00Z",
        "2026-11-00T00:00:00Z",
    ];

    // Act
    let parsed: Vec<Option<Timestamp>> = texts.iter().map(|text| Timestamp::parse(text)).collect();

    // Assert
    for (text, t) in texts.iter().zip(parsed) {
        assert_eq!(t, None, "{text}");
    }
}

#[test]
fn parse_a_signed_field_returns_none() {
    // Arrange
    let texts = [
        "+026-11-25T10:00:00Z",
        "-026-11-25T10:00:00Z",
        "2026-+1-25T10:00:00Z",
        "2026-11-+5T10:00:00Z",
        "2026-11-25T+1:00:00Z",
        "2026-11-25T-1:00:00Z",
        "2026-11-25T10:+0:00Z",
        "2026-11-25T10:00:+0Z",
    ];

    // Act
    let parsed: Vec<Option<Timestamp>> = texts.iter().map(|text| Timestamp::parse(text)).collect();

    // Assert
    for (text, t) in texts.iter().zip(parsed) {
        assert_eq!(t, None, "{text}");
    }
}

#[test]
fn parse_displayed_instants_round_trips() {
    // Arrange
    let instants: Vec<Timestamp> = [0, 59, 951_782_400, 1_792_812_345, 4_102_444_799]
        .into_iter()
        .map(Timestamp::from_unix)
        .collect();

    // Act
    let parsed: Vec<Option<Timestamp>> = instants
        .iter()
        .map(|t| Timestamp::parse(&t.to_string()))
        .collect();

    // Assert
    for (t, back) in instants.iter().zip(parsed) {
        assert_eq!(back, Some(*t));
    }
}

#[test]
fn parse_malformed_text_returns_none() {
    // Arrange
    let texts = [
        "",
        "2026-10-24",
        "2026-13-01T00:00:00Z",
        "2026-10-24T24:00:00Z",
        "2026-10-24 00:00:00Z",
    ];

    // Act
    let parsed: Vec<Option<Timestamp>> = texts.iter().map(|text| Timestamp::parse(text)).collect();

    // Assert
    for (text, t) in texts.iter().zip(parsed) {
        assert_eq!(t, None, "{text}");
    }
}

#[test]
fn parse_text_wrong_in_one_place_only_returns_none() {
    // Arrange
    let texts = [
        "2026-11x25T10:00:00Z",
        "2026-11-25T10:00x00Z",
        "2026-11-25T10:00:00X",
        "2026-11-25T10:00:60Z",
    ];

    // Act
    let parsed: Vec<Option<Timestamp>> = texts.iter().map(|text| Timestamp::parse(text)).collect();

    // Assert
    for (text, t) in texts.iter().zip(parsed) {
        assert_eq!(t, None, "{text}");
    }
}

#[test]
fn parse_the_last_day_of_each_month_reads_it() {
    // Arrange
    let texts = [
        "2026-01-31T00:00:00Z",
        "2026-02-28T00:00:00Z",
        "2024-02-29T00:00:00Z",
        "2000-02-29T00:00:00Z",
        "2026-04-30T00:00:00Z",
        "2026-12-31T23:59:59Z",
    ];

    // Act
    let shown: Vec<Option<String>> = texts
        .iter()
        .map(|text| Timestamp::parse(text).map(|t| t.to_string()))
        .collect();

    // Assert
    for (text, back) in texts.iter().zip(shown) {
        assert_eq!(back.as_deref(), Some(*text));
    }
}

#[test]
fn plus_and_since_saturate_and_clamp() {
    // Arrange
    let t = Timestamp::from_unix(100);

    // Act & Assert
    assert_eq!(t.plus(Duration::from_secs(5)).unix(), 105);
    assert_eq!(t.since(Timestamp::from_unix(40)), Duration::from_secs(60));
    assert_eq!(Timestamp::from_unix(40).since(t), Duration::ZERO);
}

#[test]
fn to_string_known_instants_reads_rfc3339() {
    // Arrange & Act & Assert
    assert_eq!(Timestamp::from_unix(0).to_string(), "1970-01-01T00:00:00Z");
    assert_eq!(
        Timestamp::from_unix(1_792_800_000).to_string(),
        "2026-10-24T00:00:00Z"
    );
    assert_eq!(
        Timestamp::from_unix(951_782_400).to_string(),
        "2000-02-29T00:00:00Z"
    );
}

#[test]
fn to_string_march_first_of_a_century_without_leap_day_reads_it() {
    // Arrange & Act & Assert
    assert_eq!(
        Timestamp::from_unix(-2_203_891_200).to_string(),
        "1900-03-01T00:00:00Z"
    );
    assert_eq!(
        Timestamp::from_unix(4_107_542_400).to_string(),
        "2100-03-01T00:00:00Z"
    );
}
