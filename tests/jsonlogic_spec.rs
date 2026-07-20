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

    if !failures.is_empty() {
        for f in &failures {
            eprintln!("{f}");
        }
        panic!("{failed} spec tests failed, {passed} passed");
    }

    println!("jsonlogic spec: {passed} passed, 0 failed");
}
