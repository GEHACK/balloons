use bode_core::print_job::PrintJob;

fn job(team_name: Option<&str>, ip: Option<&str>) -> PrintJob {
    PrintJob {
        id: 3,
        team_name: team_name.map(str::to_string),
        ip: ip.map(str::to_string),
        received_at: "12:00".to_string(),
        done: false,
    }
}

#[test]
fn code_has_the_scan_prefix() {
    assert_eq!(job(None, None).code(), "P3");
}

#[test]
fn recipient_prefers_the_team() {
    assert_eq!(job(Some("Team"), Some("10.1.2.3")).recipient(), "Team");
    assert_eq!(job(None, Some("10.1.2.3")).recipient(), "machine 10.1.2.3");
    assert_eq!(job(None, None).recipient(), "unknown team");
}
