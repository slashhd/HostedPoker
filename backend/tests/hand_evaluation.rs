//! Independent sorted-rank oracle, exhaustive census and public evaluator consumer.

#![expect(
    clippy::unwrap_used,
    reason = "test fixtures and legal generated hands must succeed"
)]
#![expect(
    clippy::indexing_slicing,
    reason = "fixed-size legal test hands and bounded combination indices"
)]

use openholdem_backend::engine::cards::{Card, Rank, Suit};
use openholdem_backend::engine::nlhe::evaluator::{
    Category, EvaluationError, HandRank, evaluate_five, evaluate_seven,
};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::{hint::black_box, time::Instant};

fn cards<const N: usize>(raw: [u8; N]) -> [Card; N] {
    raw.map(|id| Card::new(Rank::new(id % 13 + 2).unwrap(), Suit::new(id / 13).unwrap()))
}

const fn value(rank: HandRank) -> (u8, [u8; 5]) {
    let category = match rank.category() {
        Category::HighCard => 0,
        Category::Pair => 1,
        Category::TwoPair => 2,
        Category::ThreeOfAKind => 3,
        Category::Straight => 4,
        Category::Flush => 5,
        Category::FullHouse => 6,
        Category::FourOfAKind => 7,
        Category::StraightFlush => 8,
    };
    (category, rank.kickers())
}

fn oracle(raw: [u8; 5]) -> (u8, [u8; 5]) {
    let mut ranks = raw.map(|id| id % 13 + 2);
    ranks.sort_unstable_by(|left, right| right.cmp(left));
    let mut groups: Vec<(usize, u8)> = Vec::new();
    for rank in ranks {
        if let Some(group) = groups.iter_mut().find(|group| group.1 == rank) {
            group.0 += 1;
        } else {
            groups.push((1, rank));
        }
    }
    groups.sort_unstable_by(|left, right| right.cmp(left));
    let flush = raw.iter().all(|id| id / 13 == raw[0] / 13);
    let straight = if ranks == [14, 5, 4, 3, 2] {
        5
    } else if ranks.windows(2).all(|pair| pair[0] == pair[1] + 1) {
        ranks[0]
    } else {
        0
    };
    let (category, ordered) = if flush && straight > 0 {
        (8, vec![straight])
    } else if groups[0].0 == 4 {
        (7, groups.iter().map(|group| group.1).collect())
    } else if groups[0].0 == 3 && groups[1].0 == 2 {
        (6, groups.iter().map(|group| group.1).collect())
    } else if flush {
        (5, ranks.to_vec())
    } else if straight > 0 {
        (4, vec![straight])
    } else {
        let category = match (groups[0].0, groups[1].0) {
            (3, 1) => 3,
            (2, 2) => 2,
            (2, 1) => 1,
            (1, 1) => 0,
            _ => unreachable!("legal five-card group counts"),
        };
        (category, groups.iter().map(|group| group.1).collect())
    };
    let mut kickers = [0; 5];
    for (slot, rank) in kickers.iter_mut().zip(ordered) {
        *slot = rank;
    }
    (category, kickers)
}

fn oracle_seven(raw: [u8; 7]) -> (u8, [u8; 5]) {
    let mut best = (0, [0; 5]);
    for omit_first in 0..7 {
        for omit_second in omit_first + 1..7 {
            let selected: Vec<u8> = raw
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != omit_first && *index != omit_second)
                .map(|(_, id)| *id)
                .collect();
            best = best.max(oracle(selected.try_into().unwrap()));
        }
    }
    best
}

fn combinations<const N: usize>(mut visit: impl FnMut([u8; N])) {
    fn walk<const N: usize>(selected: &mut [u8; N], depth: usize, visit: &mut impl FnMut([u8; N])) {
        if depth == N {
            visit(*selected);
            return;
        }
        let start = depth.checked_sub(1).map_or(0, |index| selected[index] + 1);
        for id in start..=52 - u8::try_from(N - depth).unwrap() {
            selected[depth] = id;
            walk(selected, depth + 1, visit);
        }
    }
    walk(&mut [0; N], 0, &mut visit);
}

fn samples() -> Vec<[u8; 7]> {
    let mut rng = ChaCha8Rng::seed_from_u64(0x8_2026_1014);
    (0..100_000)
        .map(|_| {
            let mut deck = std::array::from_fn::<_, 52, _>(|index| u8::try_from(index).unwrap());
            for index in 0..7 {
                let other = rng.random_range(index..52);
                deck.swap(index, other);
            }
            std::array::from_fn(|index| deck[index])
        })
        .collect()
}

#[test]
fn exhaustive_histogram_and_seven_card_oracle_agree() {
    let expected = [
        1_302_540, 1_098_240, 123_552, 54_912, 10_200, 5_108, 3_744, 624, 40,
    ];
    let mut actual = [0_u64; 9];
    let mut independent = [0_u64; 9];
    let started = Instant::now();

    combinations(|raw| {
        let reference = oracle(raw);
        let rank = evaluate_five(&cards(raw)).unwrap();
        let evaluated = value(rank);
        assert_eq!(evaluated, reference, "five cards {raw:?}");
        let packed = reference
            .1
            .into_iter()
            .fold(u32::from(reference.0), |score, rank| {
                score * 16 + u32::from(rank)
            });
        assert_eq!(rank.packed(), packed, "packed five cards {raw:?}");
        actual[usize::from(evaluated.0)] += 1;
        independent[usize::from(reference.0)] += 1;
    });

    assert_eq!(actual, expected);
    assert_eq!(independent, expected);
    assert_eq!(actual.iter().sum::<u64>(), 2_598_960);
    println!(
        "five_card_total=2598960 histogram={actual:?} independent={independent:?} elapsed={:?}",
        started.elapsed()
    );
    let sampled = samples();
    let started = Instant::now();
    for raw in &sampled {
        assert_eq!(
            value(evaluate_seven(&cards(*raw)).unwrap()),
            oracle_seven(*raw),
            "seven cards {raw:?}"
        );
    }
    println!(
        "seven_card_oracle_samples={} seed=0x820261014 elapsed={:?}",
        sampled.len(),
        started.elapsed()
    );
}

#[test]
fn duplicate_invalid_cards_and_kicker_traps_are_detected() {
    for invalid in [0, 1, 15, 255] {
        assert_eq!(
            Rank::new(invalid),
            Err(EvaluationError::InvalidRank(invalid))
        );
    }
    for invalid in [4, 255] {
        assert_eq!(
            Suit::new(invalid),
            Err(EvaluationError::InvalidSuit(invalid))
        );
    }
    assert_eq!(
        evaluate_five(&cards([0, 0, 1, 2, 3])),
        Err(EvaluationError::DuplicateCard)
    );
    assert_eq!(
        evaluate_seven(&cards([0, 1, 2, 3, 4, 5, 0])),
        Err(EvaluationError::DuplicateCard)
    );
    let fixtures = [
        ([12, 0, 1, 2, 3], (8, [5, 0, 0, 0, 0])),
        ([8, 9, 10, 11, 12], (8, [14, 0, 0, 0, 0])),
        ([12, 13, 27, 41, 3], (4, [5, 0, 0, 0, 0])),
        ([0, 1, 2, 3, 17], (4, [6, 0, 0, 0, 0])),
        ([11, 24, 37, 50, 12], (7, [13, 14, 0, 0, 0])),
        ([11, 24, 37, 12, 25], (6, [13, 14, 0, 0, 0])),
        ([12, 25, 11, 24, 10], (2, [14, 13, 12, 0, 0])),
        ([12, 10, 7, 4, 0], (5, [14, 12, 9, 6, 2])),
    ];
    for (raw, expected) in fixtures {
        assert_eq!(value(evaluate_five(&cards(raw)).unwrap()), expected);
    }
    let stronger = [
        ([11, 24, 37, 50, 12], [11, 24, 37, 50, 10]),
        ([12, 25, 11, 24, 10], [12, 25, 11, 24, 9]),
        ([12, 25, 38, 0, 13], [11, 24, 37, 12, 25]),
        ([12, 10, 7, 4, 1], [12, 10, 7, 4, 0]),
        ([12, 25, 11, 9, 7], [12, 25, 11, 9, 6]),
        ([10, 23, 36, 12, 11], [10, 23, 36, 12, 9]),
    ];
    for (winner, loser) in stronger {
        assert!(evaluate_five(&cards(winner)).unwrap() > evaluate_five(&cards(loser)).unwrap());
    }
    let original = [12, 25, 11, 9, 7];
    let changed_suits = original.map(|id| (id + 13) % 52);
    assert_eq!(
        evaluate_five(&cards(original)),
        evaluate_five(&cards(changed_suits))
    );
    let mut permuted = cards(original);
    permuted.reverse();
    assert_eq!(evaluate_five(&cards(original)), evaluate_five(&permuted));
    assert_eq!(
        value(evaluate_seven(&cards([11, 24, 37, 12, 25, 38, 0])).unwrap()),
        (6, [14, 13, 0, 0, 0])
    );
    println!(
        "invalid ranks/suits, five/seven duplicates, wheel/royal, kicker ordering, full-house selection and suit-neutral ties verified"
    );
}

#[test]
fn release_evaluator_benchmark() {
    let input: Vec<[Card; 7]> = samples().into_iter().map(cards).collect();
    for repetition in 1..=3 {
        let started = Instant::now();
        for hand in &input {
            let five = [hand[0], hand[1], hand[2], hand[3], hand[4]];
            black_box(evaluate_five(black_box(&five)).unwrap());
        }
        println!(
            "benchmark repetition={repetition} five_card_calls={} elapsed_ns={}",
            input.len(),
            started.elapsed().as_nanos()
        );
        let started = Instant::now();
        for hand in &input {
            black_box(evaluate_seven(black_box(hand)).unwrap());
        }
        println!(
            "benchmark repetition={repetition} seven_card_calls={} subsets_per_call=21 elapsed_ns={}",
            input.len(),
            started.elapsed().as_nanos()
        );
    }
}
