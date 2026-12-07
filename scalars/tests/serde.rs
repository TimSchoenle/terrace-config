//! The `serde` adapter as a library uses it.
#![cfg(feature = "serde")]

use std::time::Duration;

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Timeouts {
    #[serde(with = "terrace_scalars::duration")]
    idle: Duration,
}

#[test]
fn serde_reads_and_writes_the_text() {
    let read: Timeouts = serde_json::from_str(r#"{"idle":"1h 30m"}"#).expect("reads");
    assert_eq!(read.idle, Duration::from_mins(90));
    assert_eq!(
        serde_json::to_string(&read).expect("writes"),
        r#"{"idle":"90m"}"#
    );
    let error =
        serde_json::from_str::<Timeouts>(r#"{"idle":"5 parsecs"}"#).expect_err("not a duration");
    assert!(error.to_string().contains("`5 parsecs`"), "{error}");
}
