use super::*;

#[test]
fn terminal_departure_solver_errors_leave_native_and_sliced_hands_unchanged() -> TestResult {
    let full = solver()?;
    let small = ChangeTable::custom(full.denominations(), CirculatingCap::new(20)?)?;
    for sliced in [false, true] {
        let mut table = table(&[20, 20], Some(&full))?;
        if sliced {
            table.enable_sliced_settlement();
        }
        start(&mut table, &[&full])?;
        let before = table.project_for(principal(0))?;
        assert_eq!(
            table.depart_hand(principal(1), &[]),
            Err(BettingError::Settlement(SettlementError::MissingSolver))
        );
        assert!(matches!(
            table.depart_hand(principal(1), &[&small]),
            Err(BettingError::Settlement(SettlementError::Chips(_)))
        ));
        assert_eq!(table.project_for(principal(0))?, before);
        assert!(table.pending_outcome().is_none());
        assert!(!table.settlement_planning());
    }
    Ok(())
}

#[test]
fn blind_only_solver_error_does_not_accept_a_terminal_or_replace_idle_seats() -> TestResult {
    let full = solver()?;
    let small = ChangeTable::custom(full.denominations(), CirculatingCap::new(1)?)?;
    for sliced in [false, true] {
        let mut table = table(&[1, 2], Some(&full))?;
        if sliced {
            table.enable_sliced_settlement();
        }
        let seats = table.seats().to_vec();
        let rejected = table.start_hand_with_entropy(
            HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), &[&small]),
            &mut ChaCha20Rng::seed_from_u64(31),
        );
        assert!(matches!(
            rejected,
            Err(StartError::Settlement(SettlementError::Chips(_)))
        ));
        assert_eq!(table.seats(), seats);
        assert!(table.hand().is_none());
        assert!(table.pending_outcome().is_none());
        assert!(!table.settlement_planning());
    }
    Ok(())
}

#[test]
fn terminal_action_solver_error_preserves_turn_board_and_contributions() -> TestResult {
    let full = solver()?;
    let small = ChangeTable::custom(full.denominations(), CirculatingCap::new(3)?)?;
    for sliced in [false, true] {
        let mut table = table(&[4, 3], Some(&full))?;
        if sliced {
            table.enable_sliced_settlement();
        }
        start(&mut table, &[&full])?;
        table.apply_action(
            principal(0),
            ActionRequest::new(Action::AllIn).with_solver(&full),
        )?;
        let before = table.project_for(principal(1))?;
        let rejected = table.apply_action(
            principal(1),
            ActionRequest::new(Action::AllIn)
                .with_solver(&full)
                .with_settlement_solvers(&[&small]),
        );
        assert!(matches!(
            rejected,
            Err(BettingError::Settlement(SettlementError::Chips(_)))
        ));
        assert_eq!(table.project_for(principal(1))?, before);
        assert!(table.pending_outcome().is_none());
        assert!(!table.settlement_planning());
    }
    Ok(())
}
