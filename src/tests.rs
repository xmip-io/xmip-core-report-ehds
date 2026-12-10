use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::outside::PATIENT_OUTSIDE;
use report::{Action, Behind, Regulations, State, Tally};

use crate::Ehds;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(&Regulations::default().with(Box::new(Ehds)).expect("held"));
}

#[test]
fn only_who_is_known_is_evidence_and_the_rest_waits_on_the_person() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&Ehds);
    assert_eq!(
        probed.tally(),
        Tally {
            evidence: 1,
            gap: 5,
            not_applicable: 0,
        }
    );
    let logged = &probed.requirement("Access logged").expect("asked").finding;
    assert_eq!(
        logged.actions(),
        [Action::outside(PATIENT_OUTSIDE)],
        "the gap PDL's access log closes the same way"
    );
}

#[test]
fn the_access_log_rests_on_where_the_audit_is_kept() {
    let composed = Composed::of("[audit]\nstorage = \"sqlite\"\nconnection = \"a.sqlite\"\n");
    let probed = composed.probed_with(&Ehds);
    let logged = &probed.requirement("Access logged").expect("asked").finding;
    assert_eq!(logged.state(), State::Gap);
    assert_eq!(
        logged.behind(),
        [Behind::setting("audit.storage", "sqlite")]
    );
    let kept = &probed
        .requirement("Access information kept")
        .expect("asked")
        .finding;
    assert!(kept.says().contains("three years"), "{}", kept.says());
}
