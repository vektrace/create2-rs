use crate::common::MockPort;
use create2::{Create, Note, NoteDuration, Opcode, SongBank};

#[test]
fn song() {
    let mut create = Create::new(MockPort::default());

    create
        .song(
            SongBank::Song1,
            &[
                Note::new(48, NoteDuration::from_ticks(1)).unwrap(),
                Note::rest(NoteDuration::from_ticks(10)),
            ],
        )
        .unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::Song as u8, 0, 2, 48, 1, 0, 10]
    );
}

#[test]
fn play() {
    let mut create = Create::new(MockPort::default());

    create.play(SongBank::Song1).unwrap();

    assert_eq!(create.port().to_robot, &[Opcode::Play as u8, 0]);
}
