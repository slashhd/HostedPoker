use super::support::{Action, FakeEngine, finish, player, start};
use openholdem_backend::engine::{errors::EngineError, money::ChipAmount, traits::GameEngine};

#[test]
fn prepared_awards_are_visible_only_after_exact_commit() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Transfer)?;
    assert_eq!(engine.project_for(player(1))?.stack, ChipAmount::new(100)?);

    finish(&mut engine)?;

    assert_eq!(engine.project_for(player(1))?.stack, ChipAmount::new(150)?);
    assert_eq!(engine.project_for(player(2))?.stack, ChipAmount::new(50)?);
    Ok(())
}

#[test]
fn projection_rejects_undealt_recipients() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;

    let result = engine.project_for(player(99));

    assert_eq!(result, Err(EngineError::UnknownParticipant(player(99))));
    Ok(())
}
