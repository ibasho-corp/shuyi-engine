//! Tests of how the writer lines old steps up with new ones ([`align`]),
//! on lists of small numbers.

use proptest::prelude::*;

use super::*;

/// The length of the longest common subsequence of `a` and `b`, by brute
/// force over the subsets of the shorter.
fn longest_common(a: &[u8], b: &[u8]) -> usize {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    (0_u32..1 << short.len())
        .filter_map(|mask| {
            let picked: Vec<u8> = (0..short.len())
                .filter(|&k| mask & (1 << k) != 0)
                .map(|k| short[k])
                .collect();
            let mut rest = long.iter();
            picked
                .iter()
                .all(|x| rest.any(|y| y == x))
                .then_some(picked.len())
        })
        .max()
        .unwrap_or(0)
}

/// What `ops` make of `old` and `new`: the items kept and written, in
/// order.
fn made(ops: &[Op], old: &[u8], new: &[u8]) -> Vec<u8> {
    ops.iter()
        .filter_map(|op| match *op {
            Op::Keep(i) => Some(old[i]),
            Op::Change(_, j) | Op::Add(j) => Some(new[j]),
            Op::Remove(_) => None,
        })
        .collect()
}

/// The old items `ops` touch, in order: each once.
fn olds(ops: &[Op]) -> Vec<usize> {
    ops.iter()
        .filter_map(|op| match *op {
            Op::Keep(i) | Op::Change(i, _) | Op::Remove(i) => Some(i),
            Op::Add(_) => None,
        })
        .collect()
}

#[test]
fn on_a_tie_the_earlier_old_item_is_kept() {
    let ops = align(&[1, 2], &[2, 1]);
    assert_eq!(ops, [Op::Add(0), Op::Keep(0), Op::Remove(1)]);
    let ops = align(&[3, 1, 1], &[1]);
    assert_eq!(ops, [Op::Remove(0), Op::Keep(1), Op::Remove(2)]);
}

/// `0..len`, and the same with its first item moved to its end.
fn first_moved_last(len: u32) -> (Vec<u32>, Vec<u32>) {
    let old: Vec<u32> = (0..len).collect();
    let mut moved = old[1..].to_vec();
    moved.push(0);
    (old, moved)
}

#[test]
fn lists_as_long_as_the_table_holds_are_lined_up_by_it() {
    // 2,048 by 2,048 cells: the most the table fills.
    let (old, moved) = first_moved_last(2_047);
    let ops = align(&old, &moved);
    let kept = ops.iter().filter(|op| matches!(op, Op::Keep(_))).count();
    assert_eq!(kept, 2_046);
}

#[test]
fn lists_too_long_for_the_table_keep_the_items_alike_at_one_place() {
    // One cell past the table: the items are lined up place by place, so
    // an item moved from the start to the end changes every item.
    let (old, moved) = first_moved_last(2_048);
    let ops = align(&old, &moved);
    assert_eq!(ops.len(), 2_048);
    assert!(
        ops.iter()
            .enumerate()
            .all(|(k, op)| *op == Op::Change(k, k))
    );
    // Two items for three at the start, the rest the same.
    let old: Vec<u32> = (0..2_100).collect();
    let new: Vec<u32> = [9_998, 9_999].into_iter().chain(3..2_100).collect();
    let ops = align(&old, &new);
    assert_eq!(
        ops[..3],
        [Op::Change(0, 0), Op::Change(1, 1), Op::Remove(2)]
    );
    assert!(
        ops[3..]
            .iter()
            .enumerate()
            .all(|(k, op)| *op == Op::Keep(k + 3))
    );
    // The first and the last changed: the items between them are kept.
    let old: Vec<u32> = (0..2_048).collect();
    let mut new = old.clone();
    new[0] = 9_998;
    new[2_047] = 9_999;
    let ops = align(&old, &new);
    assert_eq!(ops[0], Op::Change(0, 0));
    assert_eq!(ops[2_047], Op::Change(2_047, 2_047));
    assert!(
        ops[1..2_047]
            .iter()
            .enumerate()
            .all(|(k, op)| *op == Op::Keep(k + 1))
    );
    // 2,047 old items and 2,048 new: past the table by its last row and
    // its last column both.
    let (old, mut new) = first_moved_last(2_047);
    new.push(9_999);
    let ops = align(&old, &new);
    let kept = ops.iter().filter(|op| matches!(op, Op::Keep(_))).count();
    assert_eq!(kept, 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1_024))]

    /// The ops keep a longest common subsequence, make `new`, and touch
    /// each old item once, in order.
    #[test]
    fn the_ops_keep_a_longest_common_subsequence(
        old in proptest::collection::vec(0_u8..3, 0..10),
        new in proptest::collection::vec(0_u8..3, 0..10),
    ) {
        let ops = align(&old, &new);
        let kept = ops.iter().filter(|op| matches!(op, Op::Keep(_))).count();
        prop_assert_eq!(kept, longest_common(&old, &new));
        prop_assert_eq!(made(&ops, &old, &new), new.clone());
        prop_assert_eq!(olds(&ops), (0..old.len()).collect::<Vec<_>>());
    }
}
