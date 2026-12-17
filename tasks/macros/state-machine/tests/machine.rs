// OXIDEBENCH-CANARY-c456ff50b370b53bce31abe75246136c
use state_machine::{InvalidTransition, state_machine};

state_machine! {
    /// A door.
    #[derive(Clone, Debug)]
    pub machine Door(DoorState, DoorEvent) {
        states: [Closed, Open, Locked],
        events: [Push, Pull, Lock, Unlock],
        initial: Closed,
        transitions: {
            Closed + Pull => Open,
            Open + Push => Closed,
            Closed + Lock => Locked,
            Locked + Unlock => Closed,
        },
    }
}

state_machine! {
    machine Light(LightState, LightEvent) {
        states: [Off, On, Broken,],
        events: [Toggle, Smash,],
        initial: Off,
        transitions: {
            Off + Toggle => On,
            On + Toggle => Off,
            On + Toggle => Broken,
            Off + Smash => Broken,
            On + Smash => Broken
        }
    }
}

state_machine! {
    machine Stuck(StuckState, StuckEvent) {
        states: [Only],
        events: [Poke],
        initial: Only,
        transitions: {},
    }
}

mod nested {
    state_machine::state_machine! {
        pub(crate) machine Coin(Side, Flip) {
            states: [Heads, Tails],
            events: [Flip],
            initial: Heads,
            transitions: { Heads + Flip => Tails, Tails + Flip => Heads },
        }
    }
}

#[test]
fn follows_the_table() {
    let mut d = Door::new();
    assert_eq!(d.state(), DoorState::Closed);
    assert_eq!(d.fire(DoorEvent::Pull), Ok(DoorState::Open));
    assert_eq!(d.fire(DoorEvent::Push), Ok(DoorState::Closed));
    assert_eq!(d.fire(DoorEvent::Lock), Ok(DoorState::Locked));
    assert_eq!(d.state(), DoorState::Locked);
    assert_eq!(d.fire(DoorEvent::Unlock), Ok(DoorState::Closed));
}

#[test]
fn invalid_event_keeps_state() {
    let mut d = Door::default();
    d.fire(DoorEvent::Lock).unwrap();
    let err = d.fire(DoorEvent::Pull).unwrap_err();
    assert_eq!(
        err,
        InvalidTransition {
            from: DoorState::Locked,
            event: DoorEvent::Pull
        }
    );
    assert_eq!(err.to_string(), "no transition from Locked on Pull");
    assert_eq!(d.state(), DoorState::Locked);
}

#[test]
fn can_fire_matches_fire() {
    let mut d = Door::new();
    assert!(d.can_fire(DoorEvent::Pull));
    assert!(d.can_fire(DoorEvent::Lock));
    assert!(!d.can_fire(DoorEvent::Push));
    assert!(!d.can_fire(DoorEvent::Unlock));
    d.fire(DoorEvent::Pull).unwrap();
    assert!(d.can_fire(DoorEvent::Push));
    assert!(!d.can_fire(DoorEvent::Lock));
}

#[test]
fn transitions_in_table_order() {
    assert_eq!(
        Door::transitions(),
        &[
            (DoorState::Closed, DoorEvent::Pull, DoorState::Open),
            (DoorState::Open, DoorEvent::Push, DoorState::Closed),
            (DoorState::Closed, DoorEvent::Lock, DoorState::Locked),
            (DoorState::Locked, DoorEvent::Unlock, DoorState::Closed),
        ]
    );
    assert_eq!(Light::transitions().len(), 5);
    assert!(Stuck::transitions().is_empty());
}

#[test]
fn first_matching_row_wins() {
    let mut l = Light::new();
    assert_eq!(l.fire(LightEvent::Toggle), Ok(LightState::On));
    assert_eq!(l.fire(LightEvent::Toggle), Ok(LightState::Off));
    assert_eq!(l.fire(LightEvent::Smash), Ok(LightState::Broken));
    assert!(l.fire(LightEvent::Toggle).is_err());
}

#[test]
fn empty_table() {
    let mut s = Stuck::new();
    assert!(!s.can_fire(StuckEvent::Poke));
    assert_eq!(
        s.fire(StuckEvent::Poke),
        Err(InvalidTransition {
            from: StuckState::Only,
            event: StuckEvent::Poke
        })
    );
}

#[test]
fn user_attributes_and_nested_module() {
    let d = Door::new();
    let copy = d.clone();
    assert_eq!(copy.state(), d.state());
    assert!(format!("{d:?}").contains("Door"));
    let mut c = nested::Coin::new();
    c.fire(nested::Flip::Flip).unwrap();
    assert_eq!(c.state(), nested::Side::Tails);
}
