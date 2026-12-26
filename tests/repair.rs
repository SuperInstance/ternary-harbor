use ternary_harbor::*;

fn req(a: u64, p: Ternary, load: u32) -> DockingRequest {
    DockingRequest::new(AgentId(a), p, load)
}

#[test]
fn a_move_carries_the_load_or_changes_nothing() {
    let mut h = Harbor::new("h", 3, 10).unwrap();
    let mut m = HarborMaster::new("h");
    m.request_docking(&mut h, req(1, Ternary::Neutral, 5));
    let t = Tug::new(1);
    t.assist_move(&mut h, BerthId(0), BerthId(1)).unwrap();
    assert_eq!(
        (h.total_load(), h.berth_of(AgentId(1))),
        (5, Some(BerthId(1)))
    );
    h.dock_mut(BerthId(2)).unwrap().add_load(8).unwrap();
    assert!(t.assist_move(&mut h, BerthId(1), BerthId(2)).is_err());
    assert_eq!(h.berth_of(AgentId(1)), Some(BerthId(1)));
    assert_eq!(h.total_load(), 13);
}

#[test]
fn a_refused_transfer_keeps_the_load() {
    let mut a = Dock::new(BerthId(0), 10);
    let mut b = Dock::new(BerthId(1), 10);
    a.add_load(4).unwrap();
    b.start_maintenance().unwrap();
    assert!(Tug::new(1).transfer_load(&mut a, &mut b, 4).is_err());
    assert_eq!(a.current_load(), 4);
}

#[test]
fn repeated_requests_are_refused() {
    let mut h = Harbor::new("h", 2, 10).unwrap();
    let mut m = HarborMaster::new("h");
    m.request_docking(&mut h, req(1, Ternary::Neutral, 1));
    let again = m.request_docking(&mut h, req(1, Ternary::Neutral, 1));
    assert_eq!(again, PilotResult::Refused);
    assert_eq!(h.available_berths(), 1);
    assert!(Harbor::new("h", usize::MAX, 1).is_err());
}

#[test]
fn positive_requests_are_served_first_in_arrival_order() {
    let mut h = Harbor::new("h", 1, 10).unwrap();
    let mut m = HarborMaster::new("h");
    m.request_docking(&mut h, req(0, Ternary::Neutral, 1));
    for (a, p) in [
        (1, Ternary::Negative),
        (2, Ternary::Positive),
        (3, Ternary::Positive),
    ] {
        assert_eq!(m.request_docking(&mut h, req(a, p, 1)), PilotResult::Queued);
    }
    for next in [2, 3, 1] {
        Pilot::new("h").guide_out(&mut h, BerthId(0)).unwrap();
        m.process_queue(&mut h);
        assert_eq!(h.berth_of(AgentId(next)), Some(BerthId(0)));
    }
}

#[test]
fn a_reservation_is_used_and_a_storm_counts_each_agent_once() {
    let mut h = Harbor::new("h", 2, 10).unwrap();
    h.dock_mut(BerthId(1)).unwrap().reserve(AgentId(7)).unwrap();
    let got = Pilot::new("h").guide_in(&mut h, AgentId(7));
    assert_eq!(got, PilotResult::Docked(BerthId(1)));
    let mut b = Breakwater::new(2);
    let report = b.signal_storm(&[AgentId(7), AgentId(7)]);
    assert_eq!(report.evicted, [AgentId(7)]);
}
