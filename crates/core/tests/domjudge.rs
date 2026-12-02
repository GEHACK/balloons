use bode_core::domjudge::{Balloon, ContestState, Group, Team};

#[test]
fn balloon_deserializes() {
    let json = r##"{
      "balloonid": 41,
      "time": "1731500123.456789000",
      "problem": "B",
      "contestproblem": { "id": "fltcmp", "label": "B", "rgb": "#ff0000", "color": "red" },
      "team": "t41: Team DOMjudge",
      "teamid": "41",
      "location": "Room 2, seat 14",
      "affiliation": "TU Eindhoven",
      "total": [],
      "done": false
    }"##;
    let b: Balloon = serde_json::from_str(json).unwrap();
    assert_eq!(b.balloon_id, 41);
    assert_eq!(b.location.as_deref(), Some("Room 2, seat 14"))
}

#[test]
fn groups_parsing() {
    let json = r#"{ "id": "41", "group_ids": ["3", "7"], "name": "Team DOMjudge" }"#;
    let t: Team = serde_json::from_str(json).unwrap();
    assert!(t.group_ids.iter().eq(["3", "7"].iter()))
}

#[test]
fn contest_parsing() {
    let test_cases = [
        (r#"{ "frozen": null, "thawed": null }"#, false),
        (
            r#"{ "frozen": "2026-11-13T15:00:00.000+01:00", "thawed": null }"#,
            true,
        ),
        (
            r#"{ "frozen": "2026-11-13T15:00:00.000+01:00", "thawed": "2026-11-13T17:30:00.000+01:00" }"#,
            false,
        ),
    ];
    for (json, res) in test_cases {
        contest_state_check(json, res)
    }
}

fn contest_state_check(json: &str, expected_state: bool) {
    let s: ContestState = serde_json::from_str(json).unwrap();
    assert_eq!(s.is_frozen(), expected_state, "state: {json}")
}

#[test]
fn group_from_domjudge() {
    // As DOMjudge `main` answers `/contests/demo/groups`, shortened.
    let json = r##"[
        {"hidden":false,"types":["scoring"],"id":"participants","icpc_id":null,"name":"Participants","sortorder":0},
        {"hidden":true,"id":"system","name":"System","color":"#ff2bea"},
        {"id":"old","name":"Without the hidden field"}
    ]"##;

    let groups: Vec<Group> = serde_json::from_str(json).unwrap();

    assert_eq!(groups[0].id, "participants");
    assert_eq!(groups[0].name, "Participants");
    assert!(!groups[0].hidden);
    assert!(groups[1].hidden);
    assert!(!groups[2].hidden);
}
