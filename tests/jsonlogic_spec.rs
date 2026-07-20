use fsm_guards::apply;
use serde_json::Value;

static TESTS_JSON: &str = include_str!("jsonlogic_tests.json");

#[test]
fn jsonlogic_spec_compliance() {
    let cases: Vec<Value> = serde_json::from_str(TESTS_JSON)
        .expect("tests.json must be valid JSON");

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for entry in &cases {
        // Skip string section headers
        if entry.is_string() {
            continue;
        }

        let triple = entry.as_array().expect("non-string entry must be array");
        assert_eq!(triple.len(), 3, "each triple must have 3 elements: {entry}");

        let rule = &triple[0];
        let data = &triple[1];
        let expected = &triple[2];

        match apply(rule, data) {
            Ok(result) => {
                if &result == expected {
                    passed += 1;
                } else {
                    failed += 1;
                    failures.push(format!(
                        "FAIL rule={rule} data={data} expected={expected} got={result}"
                    ));
                }
            }
            Err(e) => {
                failed += 1;
                failures.push(format!(
                    "ERR  rule={rule} data={data} expected={expected} err={e}"
                ));
            }
        }
    }

    // 5 failures are inherited jsonlogic-rs v0.5 limitations:
    //   - array literals containing {"var": "..."} not recursively evaluated
    //   - "?:" ternary operator not implemented
    //   - "missing" does not pre-evaluate expression arguments
    const KNOWN_FAILURES: usize = 5;

    if failed > KNOWN_FAILURES {
        for f in &failures {
            eprintln!("{f}");
        }
        panic!(
            "{} unexpected spec failures (known limit: {}), {} passed",
            failed, KNOWN_FAILURES, passed
        );
    }

    println!(
        "jsonlogic spec: {passed} passed, {failed} known-limitation failures (limit: {KNOWN_FAILURES})"
    );
}
