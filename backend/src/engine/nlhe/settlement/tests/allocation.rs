use super::*;
use crate::engine::settlement::Settlement;

#[test]
fn global_allocation_preserves_chips_that_sequential_payout_would_break() -> TestResult {
    let solver = solver()?;
    let mut table = table(&[4, 2, 2], Some(&solver))?;
    start(&mut table, &[&solver])?;
    let hand = table.hand.as_mut().ok_or("hand")?;
    let counts = [[1, 0, 1], [0, 1, 0], [0, 1, 0]];
    let results = [4, 3, 1]
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let value = ChipAmount::new(value)?;
            Ok(Settlement::new(
                principal(u64::try_from(index)?),
                value,
                value,
            ))
        })
        .collect::<TestResult<Vec<_>>>()?;
    for (player, counts) in hand.players.iter_mut().zip(counts) {
        let source = Inventory::new(solver.denominations(), &counts, CirculatingCap::new(1000)?)?;
        player.stack = ChipAmount::ZERO;
        player.committed = source.value();
        player.inventory = Some(source.empty());
        player.contribution_inventory = Some(source);
    }
    let mut allocation = escrow::Allocation::new(hand, &results, &[&solver])?;
    assert!(allocation.advance(hand, &[&solver])?.is_none());
    let mut prepared = None;
    for _ in 0..10_000 {
        if let Some(players) = allocation.advance(hand, &[&solver])? {
            prepared = Some(players);
            break;
        }
    }
    let players = prepared.ok_or("allocation failed to resume")?;
    let counts = players
        .iter()
        .map(|player| Ok(player.inventory().ok_or("inventory")?.counts().to_vec()))
        .collect::<TestResult<Vec<_>>>()?;
    assert_eq!(counts, [vec![0, 2, 0], vec![0, 0, 1], vec![1, 0, 0]]);
    assert_eq!(
        players
            .iter()
            .map(|player| player.stack().value())
            .collect::<Vec<_>>(),
        [4, 3, 1]
    );
    Ok(())
}

#[test]
fn impossible_source_refund_permits_exchange_only_after_search_finishes() -> TestResult {
    let solver = solver()?;
    let mut table = table(&[3, 3], Some(&solver))?;
    start(&mut table, &[&solver])?;
    let hand = table.hand.as_mut().ok_or("hand")?;
    for player in &mut hand.players {
        let source = Inventory::new(
            solver.denominations(),
            &[0, 0, 1],
            CirculatingCap::new(1000)?,
        )?;
        player.stack = ChipAmount::ZERO;
        player.committed = source.value();
        player.inventory = Some(source.empty());
        player.contribution_inventory = Some(source);
    }
    let results = [
        Settlement::new(principal(0), ChipAmount::new(1)?, ChipAmount::ZERO)
            .with_refund(ChipAmount::new(1)?),
        Settlement::new(principal(1), ChipAmount::new(5)?, ChipAmount::new(5)?),
    ];
    let frozen = hand.players().to_vec();
    let mut allocation = escrow::Allocation::new(hand, &results, &[&solver])?;
    assert!(allocation.advance(hand, &[&solver])?.is_none());
    let mut prepared = None;
    for _ in 0..10_000 {
        if let Some(players) = allocation.advance(hand, &[&solver])? {
            prepared = Some(players);
            break;
        }
    }
    let players = prepared.ok_or("exchange never completed")?;
    let counts = players
        .iter()
        .map(|player| Ok(player.inventory().ok_or("inventory")?.counts().to_vec()))
        .collect::<TestResult<Vec<_>>>()?;
    assert_eq!(counts, [vec![1, 0, 0], vec![0, 1, 1]]);
    assert_eq!(hand.players(), frozen);
    Ok(())
}
