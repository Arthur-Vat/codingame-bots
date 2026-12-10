use super::*;
use serde_json::json;

fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cg-bank-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn fnv64_known_values() {
    assert_eq!(fnv64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv64(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn roundtrip_keeps_header_and_records() {
    let d = dir("roundtrip");
    let mut h = Header::new("measure", "opening", 1);
    h.seeds.insert("master".to_string(), 20261211);
    h.extra = json!({"k": 2});
    let p = d.join("m.jsonl");
    write_jsonl(&p, &h, (0..3).map(|i| json!({"pid": i, "future": "x"}))).unwrap();
    let (h2, rs): (Header, Vec<Value>) = read_jsonl(&p).unwrap();
    assert_eq!(h, h2);
    assert_eq!(rs.len(), 3);
    assert_eq!(rs[1]["future"], "x");
    let text = std::fs::read_to_string(&p).unwrap();
    assert!(text.starts_with("{\"kind\":\"header\",\"stage\":\"measure\""));
}

#[test]
fn a_file_without_header_is_refused() {
    let d = dir("nohdr");
    let p = d.join("x.jsonl");
    std::fs::write(&p, "{\"pid\":1}\n").unwrap();
    assert!(read_jsonl::<Value>(&p).is_err());
    std::fs::write(&p, "").unwrap();
    assert!(read_jsonl::<Value>(&p).is_err());
}

#[test]
fn check_inputs_names_the_changed_file() {
    let d = dir("inputs");
    let input = d.join("proposals.jsonl");
    std::fs::write(&input, "one\n").unwrap();
    let mut h = Header::new("measure", "opening", 1);
    h.inputs.push(Input {
        file: "proposals.jsonl".into(),
        fnv64: fingerprint(&input).unwrap(),
    });
    check_inputs(&h, &d).unwrap();
    std::fs::write(&input, "two\n").unwrap();
    let err = check_inputs(&h, &d).unwrap_err().to_string();
    assert!(err.contains("proposals.jsonl"), "{err}");
    std::fs::remove_file(&input).unwrap();
    let err = check_inputs(&h, &d).unwrap_err().to_string();
    assert!(err.contains("proposals.jsonl"), "{err}");
}
