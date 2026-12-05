use super::super::{Planner, reference};
use super::slices::complete;
use super::{SearchOutcome, TestResult, inventory, plan, settlements};
use std::collections::BTreeSet;

#[test]
fn matches_independent_per_chip_assignments_for_all_small_targets_and_refunds() -> TestResult {
    for ones in 0_u32..=2 {
        for twos in 0..=2 {
            for threes in 0..=2 {
                let source = inventory(&[1, 2, 3], &[ones.min(1), twos, threes], 100)?;
                let other = inventory(&[1, 2, 3], &[ones.saturating_sub(1), 0, 0], 100)?;
                let empty = source.empty();
                let chips: Vec<_> = (0..ones)
                    .map(|unit| (1_u64, unit == 0))
                    .chain((0..twos).map(|_| (2, true)))
                    .chain((0..threes).map(|_| (3, true)))
                    .collect();
                let mut reachable = BTreeSet::new();
                for assignment in 0..3_usize.pow(u32::try_from(chips.len())?) {
                    let mut digits = assignment;
                    let mut targets = [0_u64; 3];
                    let mut retained = 0;
                    for &(value, from_source) in &chips {
                        let destination = digits % 3;
                        digits /= 3;
                        *targets.get_mut(destination).ok_or("destination")? += value;
                        if from_source && destination == 0 {
                            retained += value;
                        }
                    }
                    reachable.insert((targets, retained));
                }
                let total = source.value().value() + other.value().value();
                for first in 0..=total {
                    for second in 0..=total - first {
                        let third = total - first - second;
                        for refund in 0..=first.min(source.value().value()) {
                            let targets = [first, second, third];
                            let possible = reachable
                                .iter()
                                .any(|&(values, retained)| values == targets && retained >= refund);
                            let results =
                                settlements(&[(first - refund, refund), (second, 0), (third, 0)])?;

                            let outcome = plan(&[&source, &other, &empty], &results, 100_000)?;
                            assert_eq!(
                                outcome,
                                reference::plan(&[&source, &other, &empty], &results, 100_000)?
                            );
                            assert_eq!(
                                outcome,
                                complete(
                                    &mut Planner::new(&[&source, &other, &empty], &results)?,
                                    1
                                )?
                            );

                            match outcome {
                                SearchOutcome::Found(credits) => {
                                    assert!(
                                        possible,
                                        "targets {targets:?}, refund {refund}, stock {ones}/{twos}/{threes}"
                                    );
                                    assert_eq!(
                                        credits
                                            .iter()
                                            .map(|credit| credit.value().value())
                                            .collect::<Vec<_>>(),
                                        targets
                                    );
                                    let aggregate = credits
                                        .iter()
                                        .try_fold(empty.clone(), |sum, credit| sum.merge(credit))?;
                                    assert_eq!(aggregate.counts(), [ones, twos, threes]);
                                    let retained: u64 = credits
                                        .first()
                                        .ok_or("refund credit")?
                                        .counts()
                                        .iter()
                                        .zip(source.counts())
                                        .zip(source.denominations().values())
                                        .map(|((&paid, &owned), &value)| {
                                            u64::from(paid.min(owned)) * value
                                        })
                                        .sum();
                                    assert!(retained >= refund);
                                }
                                SearchOutcome::Impossible => assert!(
                                    !possible,
                                    "targets {targets:?}, refund {refund}, stock {ones}/{twos}/{threes}"
                                ),
                                SearchOutcome::Exhausted => {
                                    return Err("tiny search exceeded budget".into());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
