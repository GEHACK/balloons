use bode_core::map::MapUrl;

fn url(s: &str) -> MapUrl {
    MapUrl(s.to_string())
}

#[test]
fn fills_in_the_team() {
    let map = url("https://loom.example/api/map-image?team_id={team_id}&seat={location}");

    assert_eq!(
        map.for_team("41", Some("R1.23")).as_deref(),
        Some("https://loom.example/api/map-image?team_id=41&seat=R1.23")
    );
}

#[test]
fn encodes_values() {
    let map = url("https://maps.example/{team_id}.png?at={location}");

    assert_eq!(
        map.for_team("a b/c", Some("hall 1&2")).as_deref(),
        Some("https://maps.example/a%20b%2Fc.png?at=hall%201%262")
    );
}

#[test]
fn missing_location_is_empty() {
    let map = url("https://maps.example/?seat={location}");

    assert_eq!(
        map.for_team("41", None).as_deref(),
        Some("https://maps.example/?seat=")
    );
}

#[test]
fn empty_means_no_maps() {
    assert_eq!(MapUrl::default().for_team("41", None), None);
    assert_eq!(url("  ").normalized(), MapUrl::default());
    assert_eq!(
        url("  https://maps.example/{team_id}.png \n").normalized(),
        url("https://maps.example/{team_id}.png")
    );
    assert_eq!(MapUrl::default().validate(), Ok(()));
}

#[test]
fn validates() {
    assert_eq!(url("https://maps.example/{team_id}.png").validate(), Ok(()));
    assert_eq!(url("http://maps.example/static.png").validate(), Ok(()));
    assert_eq!(
        url("maps.example/{team_id}").validate(),
        Err("The map URL must start with http:// or https://.".to_string())
    );
    assert_eq!(
        url("https://maps.example/{team}").validate(),
        Err("The map URL has {team}; it can only hold {team_id} and {location}.".to_string())
    );
    assert_eq!(
        url("https://maps.example/{team_id").validate(),
        Err("The map URL has {team_id; it can only hold {team_id} and {location}.".to_string())
    );
}
