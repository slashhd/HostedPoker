use super::super::{Planner, reference};
use super::{Inventory, SearchOutcome, TestResult, inventory, settlements};

pub(super) fn complete(
    planner: &mut Planner,
    budget: u64,
) -> TestResult<SearchOutcome<Vec<Inventory>>> {
    for _ in 0..10_000 {
        match planner.advance(budget)? {
            SearchOutcome::Exhausted => {}
            terminal @ (SearchOutcome::Found(_) | SearchOutcome::Impossible) => {
                return Ok(terminal);
            }
        }
    }
    Err("small search did not complete across bounded slices".into())
}

#[test]
fn owned_slices_match_recursive_search_through_refund_backtracking_and_impossibility() -> TestResult
{
    let cases = [
        ([1, 2, 1], [0, 0, 0], [(4, 0), (3, 0), (1, 0)]),
        ([0, 1, 1], [1, 1, 0], [(1, 2), (4, 0), (1, 0)]),
        ([0, 1, 2], [0, 0, 0], [(4, 0), (4, 0), (0, 0)]),
        ([0, 0, 1], [2, 0, 0], [(0, 1), (4, 0), (0, 0)]),
        ([2, 0, 0], [0, 0, 1], [(1, 0), (4, 0), (0, 0)]),
    ];
    for (first, second, entitlements) in cases {
        for refund_last in [false, true] {
            let (mut planner, expected) = {
                let first = inventory(&[1, 2, 3], &first, 100)?;
                let second = inventory(&[1, 2, 3], &second, 100)?;
                let empty = first.empty();
                let mut sources = [&first, &second, &empty];
                let mut results = settlements(&entitlements)?;
                if refund_last {
                    sources.swap(0, 2);
                    results.swap(0, 2);
                }
                (
                    Planner::new(&sources, &results)?,
                    reference::plan(&sources, &results, 100_000)?,
                )
            };
            assert_eq!(planner.advance(0)?, SearchOutcome::Exhausted);
            assert_eq!(planner.advance(1)?, SearchOutcome::Exhausted);
            for budget in [1, 2, 7, 100_000] {
                let mut continuation = planner.clone();
                assert_eq!(continuation.advance(0)?, SearchOutcome::Exhausted);
                assert_eq!(complete(&mut continuation, budget)?, expected);
                assert_eq!(continuation.advance(0)?, expected);
            }
            assert_eq!(complete(&mut planner, 1)?, expected);
        }
    }
    Ok(())
}

#[test]
fn single_node_slices_complete_at_room_limits_and_with_only_units() -> TestResult {
    for values in [vec![1], vec![1, 2, 3, 5, 7, 11, 13, 1_000_000]] {
        let mut counts = vec![0; values.len()];
        *counts.first_mut().ok_or("units")? = 1_000_000;
        let source = inventory(&values, &counts, 1_000_000)?;
        let empty = source.empty();
        let mut sources = vec![&empty; 10];
        *sources.last_mut().ok_or("last source")? = &source;
        let mut entitlements = [(100_000, 0); 10];
        *entitlements.last_mut().ok_or("refund seat")? = (99_999, 1);
        let results = settlements(&entitlements)?;
        let mut planner = Planner::new(&sources, &results)?;

        let outcome = complete(&mut planner, 1)?;

        *counts.first_mut().ok_or("units")? = 100_000;
        assert_eq!(
            outcome,
            SearchOutcome::Found(vec![inventory(&values, &counts, 1_000_000)?; 10])
        );
    }
    Ok(())
}
