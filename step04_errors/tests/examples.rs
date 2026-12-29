use std::path::Path;
use step04_errors::*;

const EXAMPLE: &str = "1,temp,20\n2,rpm\n3,fuel,abc\n4,warp,9\n5,fuel,101\n6,temp,-5\n";

#[test]
fn parses_valid_records() {
    assert_eq!(
        parse_record("7,rpm,9000"),
        Ok(Record {
            id: 7,
            sensor: Sensor::Rpm,
            value: 9000
        })
    );
}

#[test]
fn reports_missing_fields() {
    assert_eq!(parse_record(""), Err(ParseError::MissingField("id")));
    assert_eq!(parse_record("7"), Err(ParseError::MissingField("sensor")));
    assert_eq!(
        parse_record("7,temp,"),
        Err(ParseError::MissingField("value"))
    );
}

#[test]
fn reports_bad_values() {
    assert!(matches!(
        parse_record("-7,temp,1"),
        Err(ParseError::BadNumber(_))
    ));
    assert!(matches!(
        parse_record("7,temp,1.5"),
        Err(ParseError::BadNumber(_))
    ));
    assert_eq!(
        parse_record("7,warp,1"),
        Err(ParseError::UnknownSensor("warp".to_string()))
    );
    assert_eq!(
        parse_record("7,temp,151"),
        Err(ParseError::OutOfRange {
            sensor: Sensor::Temp,
            value: 151
        })
    );
}

#[test]
fn errors_are_readable() {
    let err = parse_record("7,warp,1").unwrap_err();
    assert_eq!(err.to_string(), "unknown sensor: warp");
    let err = LoadError::Parse {
        line: 3,
        source: err,
    };
    assert_eq!(err.to_string(), "line 3: unknown sensor: warp");
}

#[test]
fn load_reports_missing_file() {
    assert!(matches!(
        load(Path::new("no/such/file")),
        Err(LoadError::Io(_))
    ));
}

#[test]
fn load_stops_at_first_bad_line() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    assert!(matches!(
        load(&path),
        Err(LoadError::Parse { line: 13, .. })
    ));
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), 15);
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), 40);
}
