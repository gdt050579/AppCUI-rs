use crate::prelude::*;
use crate::ui::editor::{Command, Editor, Flags};

mod folds_tests {
    use super::super::{Fold, Folds};

    const FOLDED_BIT: u32 = 0x8000_0000;

    fn ranges(folds: &Folds) -> Vec<(u32, u32)> {
        folds.folds().iter().map(|f| (f.start_line(), f.count())).collect()
    }

    fn end_line(start: u32, count: u32) -> u32 {
        start + count - 1
    }

    /// Pairs `i < j` must be disjoint (`e_i < s_j`) or strictly nested (`s_i < s_j && e_i > e_j`).
    fn assert_folds_invariant(folds: &Folds) {
        let ranges = ranges(folds);
        for w in ranges.windows(2) {
            assert!(w[0].0 < w[1].0, "folds must be sorted by start_line: {ranges:?}");
        }
        for i in 0..ranges.len() {
            let (s1, c1) = ranges[i];
            let e1 = end_line(s1, c1);
            for j in (i + 1)..ranges.len() {
                let (s2, c2) = ranges[j];
                let e2 = end_line(s2, c2);
                let disjoint = e1 < s2;
                let strictly_nested = s1 < s2 && e1 > e2;
                assert!(
                    disjoint || strictly_nested,
                    "invalid fold pair ({s1},{c1})..={e1} vs ({s2},{c2})..={e2} in {ranges:?}"
                );
            }
        }
    }

    struct AddCase {
        existing: &'static [(u32, u32)],
        new: (u32, u32),
        accept: bool,
        label: &'static str,
    }

    fn run_add_case(case: &AddCase) {
        let mut folds = Folds::new();
        for &(start, count) in case.existing {
            assert!(
                folds.add(Fold::new(start, count, true).unwrap()),
                "{}: setup add ({start}, {count})",
                case.label
            );
            assert_folds_invariant(&folds);
        }
        let before = ranges(&folds);
        let ok = match Fold::new(case.new.0, case.new.1, true) {
            Some(f) => folds.add(f),
            None => false,
        };
        assert_eq!(
            ok, case.accept,
            "{}: existing={:?} + ({}, {})",
            case.label, case.existing, case.new.0, case.new.1
        );
        if case.accept {
            let mut expected = before;
            let pos = expected.partition_point(|&(s, _)| s < case.new.0);
            expected.insert(pos, case.new);
            assert_eq!(ranges(&folds), expected, "{}: existing={:?} + {:?}", case.label, case.existing, case.new);
            assert_folds_invariant(&folds);
        } else {
            assert_eq!(ranges(&folds), before, "{}: folds must be unchanged on reject", case.label);
        }
    }

    const ADD_CASES: &[AddCase] = &[
        // Empty / single
        AddCase {
            existing: &[],
            new: (10, 5),
            accept: true,
            label: "1 empty accept",
        },
        AddCase {
            existing: &[(10, 5)],
            new: (10, 5),
            accept: false,
            label: "2 duplicate start same count",
        },
        AddCase {
            existing: &[(10, 5)],
            new: (10, 3),
            accept: false,
            label: "3 duplicate start smaller count",
        },
        AddCase {
            existing: &[(10, 5)],
            new: (10, 10),
            accept: false,
            label: "4 duplicate start larger count",
        },
        // Disjoint
        AddCase {
            existing: &[(10, 5)],
            new: (20, 5),
            accept: true,
            label: "5 disjoint after",
        },
        AddCase {
            existing: &[(20, 5)],
            new: (10, 5),
            accept: true,
            label: "6 disjoint before",
        },
        AddCase {
            existing: &[(10, 5)],
            new: (15, 5),
            accept: true,
            label: "7 touching after",
        },
        AddCase {
            existing: &[(10, 5)],
            new: (14, 5),
            accept: false,
            label: "8 shared boundary start",
        },
        // Strict nesting (accept)
        AddCase {
            existing: &[(10, 20)],
            new: (12, 5),
            accept: true,
            label: "9 new inside existing",
        },
        AddCase {
            existing: &[(12, 5)],
            new: (10, 20),
            accept: true,
            label: "10 new contains existing",
        },
        AddCase {
            existing: &[(10, 20)],
            new: (11, 18),
            accept: true,
            label: "11 inside not sharing boundaries",
        },
        AddCase {
            existing: &[(10, 20)],
            new: (10, 18),
            accept: false,
            label: "12 shared start with outer",
        },
        AddCase {
            existing: &[(10, 20)],
            new: (12, 18),
            accept: false,
            label: "13 shared end with outer",
        },
        // Partial overlap (reject)
        AddCase {
            existing: &[(10, 10)],
            new: (15, 10),
            accept: false,
            label: "14 partial overlap forward",
        },
        AddCase {
            existing: &[(15, 10)],
            new: (10, 10),
            accept: false,
            label: "15 partial overlap backward",
        },
        AddCase {
            existing: &[(10, 10)],
            new: (5, 10),
            accept: false,
            label: "16 partial overlap before",
        },
        AddCase {
            existing: &[(10, 10)],
            new: (15, 5),
            accept: false,
            label: "17 shared end with existing",
        },
        AddCase {
            existing: &[(10, 10)],
            new: (15, 4),
            accept: true,
            label: "18 contained strict inside",
        },
        // Multiple existing, predecessor walk
        AddCase {
            existing: &[(0, 100), (50, 10)],
            new: (70, 10),
            accept: true,
            label: "19 disjoint from inner contained in outer",
        },
        AddCase {
            existing: &[(0, 100), (50, 10)],
            new: (55, 3),
            accept: true,
            label: "20 inside inner and outer",
        },
        AddCase {
            existing: &[(0, 100), (50, 10)],
            new: (55, 20),
            accept: false,
            label: "21 partial overlap with inner",
        },
        AddCase {
            existing: &[(0, 100), (50, 10)],
            new: (40, 30),
            accept: true,
            label: "22 contains inner",
        },
        AddCase {
            existing: &[(0, 100), (50, 10)],
            new: (40, 25),
            accept: true,
            label: "23 contains inner shorter",
        },
        AddCase {
            existing: &[(0, 100), (50, 10)],
            new: (55, 50),
            accept: false,
            label: "24 partial overlap with inner extended",
        },
        AddCase {
            existing: &[(0, 100), (50, 10)],
            new: (110, 5),
            accept: true,
            label: "25 disjoint from both",
        },
        // Multiple existing, forward walk
        AddCase {
            existing: &[(20, 5), (40, 5)],
            new: (10, 5),
            accept: true,
            label: "26 disjoint before both",
        },
        AddCase {
            existing: &[(20, 5), (40, 5)],
            new: (10, 50),
            accept: true,
            label: "27 contains both",
        },
        AddCase {
            existing: &[(20, 5), (40, 5)],
            new: (10, 20),
            accept: true,
            label: "28 contains first disjoint from second",
        },
        AddCase {
            existing: &[(20, 5), (40, 5)],
            new: (10, 35),
            accept: false,
            label: "29 shared end with second",
        },
        AddCase {
            existing: &[(20, 5), (40, 5)],
            new: (10, 36),
            accept: true,
            label: "30 contains both extended",
        },
        // Deep nesting
        AddCase {
            existing: &[(0, 100), (10, 80), (20, 60)],
            new: (30, 40),
            accept: true,
            label: "31 deep inside all",
        },
        AddCase {
            existing: &[(0, 100), (10, 80), (20, 60)],
            new: (15, 70),
            accept: true,
            label: "32 inside middle layer",
        },
        AddCase {
            existing: &[(0, 100), (10, 80), (20, 60)],
            new: (5, 90),
            accept: true,
            label: "33 contains middle layer",
        },
        AddCase {
            existing: &[(0, 100), (10, 80), (20, 60)],
            new: (25, 80),
            accept: false,
            label: "34 partial overlap outer end",
        },
        // Edge values (via add)
        AddCase {
            existing: &[],
            new: (0, 1),
            accept: true,
            label: "35 single line at start",
        },
        AddCase {
            existing: &[],
            new: (u32::MAX - 1, 1),
            accept: true,
            label: "36 max start valid",
        },
        AddCase {
            existing: &[],
            new: (0, 0),
            accept: false,
            label: "37 count zero",
        },
        AddCase {
            existing: &[],
            new: (u32::MAX, 1),
            accept: false,
            label: "38 overflow",
        },
        AddCase {
            existing: &[],
            new: (0, FOLDED_BIT),
            accept: false,
            label: "39 count at folded bit",
        },
    ];

    #[test]
    fn folds_add_scenarios() {
        for case in ADD_CASES {
            run_add_case(case);
        }
    }

    #[test]
    fn fold_new_validation() {
        assert!(Fold::new(0, 1, true).is_some());
        assert!(Fold::new(u32::MAX - 1, 1, true).is_some());
        assert!(Fold::new(0, 0, true).is_none());
        assert!(Fold::new(u32::MAX, 1, true).is_none());
        assert!(Fold::new(0, FOLDED_BIT, true).is_none());
        assert!(Fold::new(0, FOLDED_BIT - 1, true).is_some());
    }

    #[test]
    fn fold_end_line() {
        let f = Fold::new(10, 5, true).unwrap();
        assert_eq!(f.start_line(), 10);
        assert_eq!(f.count(), 5);
        assert_eq!(f.end_line(), 14);
        assert!(f.is_folded());
    }

    #[test]
    fn folds_build_via_add() {
        let expected = &[(0, 100), (50, 10), (55, 3)];
        let mut folds = Folds::new();
        for &(start, count) in expected {
            assert!(folds.add(Fold::new(start, count, true).unwrap()));
        }
        assert_eq!(ranges(&folds), expected);
        assert_folds_invariant(&folds);
    }

    #[test]
    fn folds_clear() {
        let mut folds = Folds::new();
        assert!(folds.add(Fold::new(10, 5, true).unwrap()));
        assert!(folds.add(Fold::new(20, 5, true).unwrap()));
        folds.clear();
        assert!(folds.folds().is_empty());
        assert!(folds.add(Fold::new(1, 2, true).unwrap()));
        assert_folds_invariant(&folds);
    }
}

mod line_to_fold_tests {
    use super::super::{Fold, Folds};

    fn build_folds(ranges: &[(u32, u32)]) -> Folds {
        let mut folds = Folds::new();
        for &(start, count) in ranges {
            assert!(folds.add(Fold::new(start, count, true).unwrap()), "setup ({start}, {count})");
        }
        folds
    }

    fn assert_line_to_fold(folds: &Folds, line: u32, expected: Option<(u32, u32)>, label: &str) {
        match folds.line_to_fold(line) {
            None => assert_eq!(expected, None, "{label}: line {line}"),
            Some(f) => {
                let (start, count) = expected.expect("{label}: expected None");
                assert_eq!(f.start_line(), start, "{label}: line {line} start");
                assert_eq!(f.count(), count, "{label}: line {line} count");
            }
        }
    }

    struct LineToFoldCase {
        folds: &'static [(u32, u32)],
        line: u32,
        expected: Option<(u32, u32)>,
        label: &'static str,
    }

    const CASES: &[LineToFoldCase] = &[
        // Empty
        LineToFoldCase {
            folds: &[],
            line: 0,
            expected: None,
            label: "empty any line",
        },
        // Single fold (10, 5) => lines 10..=14
        LineToFoldCase {
            folds: &[(10, 5)],
            line: 9,
            expected: None,
            label: "single before",
        },
        LineToFoldCase {
            folds: &[(10, 5)],
            line: 10,
            expected: Some((10, 5)),
            label: "single at start",
        },
        LineToFoldCase {
            folds: &[(10, 5)],
            line: 12,
            expected: Some((10, 5)),
            label: "single inside",
        },
        LineToFoldCase {
            folds: &[(10, 5)],
            line: 14,
            expected: Some((10, 5)),
            label: "single at end",
        },
        LineToFoldCase {
            folds: &[(10, 5)],
            line: 15,
            expected: None,
            label: "single after",
        },
        // Disjoint (10,5)=10..14, (20,5)=20..24
        LineToFoldCase {
            folds: &[(10, 5), (20, 5)],
            line: 15,
            expected: None,
            label: "disjoint gap",
        },
        LineToFoldCase {
            folds: &[(10, 5), (20, 5)],
            line: 14,
            expected: Some((10, 5)),
            label: "disjoint first end",
        },
        LineToFoldCase {
            folds: &[(10, 5), (20, 5)],
            line: 20,
            expected: Some((20, 5)),
            label: "disjoint second start",
        },
        // Touching (10,5) ends 14, (15,5) starts 15
        LineToFoldCase {
            folds: &[(10, 5), (15, 5)],
            line: 14,
            expected: Some((10, 5)),
            label: "touching first end",
        },
        LineToFoldCase {
            folds: &[(10, 5), (15, 5)],
            line: 15,
            expected: Some((15, 5)),
            label: "touching second start",
        },
        // Nested: outer (10,20)=10..29, inner (12,5)=12..16
        LineToFoldCase {
            folds: &[(10, 20), (12, 5)],
            line: 10,
            expected: Some((10, 20)),
            label: "nested outer start only",
        },
        LineToFoldCase {
            folds: &[(10, 20), (12, 5)],
            line: 11,
            expected: Some((10, 20)),
            label: "nested between outer start and inner",
        },
        LineToFoldCase {
            folds: &[(10, 20), (12, 5)],
            line: 12,
            expected: Some((12, 5)),
            label: "nested inner start",
        },
        LineToFoldCase {
            folds: &[(10, 20), (12, 5)],
            line: 16,
            expected: Some((12, 5)),
            label: "nested inner end",
        },
        LineToFoldCase {
            folds: &[(10, 20), (12, 5)],
            line: 17,
            expected: Some((10, 20)),
            label: "nested after inner before outer end",
        },
        LineToFoldCase {
            folds: &[(10, 20), (12, 5)],
            line: 29,
            expected: Some((10, 20)),
            label: "nested outer end",
        },
        LineToFoldCase {
            folds: &[(10, 20), (12, 5)],
            line: 30,
            expected: None,
            label: "nested past outer",
        },
        // Three levels: (0,100), (10,80), (20,60), (30,40)
        LineToFoldCase {
            folds: &[(0, 100), (10, 80), (20, 60), (30, 40)],
            line: 0,
            expected: Some((0, 100)),
            label: "deep outer start",
        },
        LineToFoldCase {
            folds: &[(0, 100), (10, 80), (20, 60), (30, 40)],
            line: 15,
            expected: Some((10, 80)),
            label: "deep middle layer",
        },
        LineToFoldCase {
            folds: &[(0, 100), (10, 80), (20, 60), (30, 40)],
            line: 35,
            expected: Some((30, 40)),
            label: "deep innermost",
        },
        LineToFoldCase {
            folds: &[(0, 100), (10, 80), (20, 60), (30, 40)],
            line: 69,
            expected: Some((30, 40)),
            label: "deep innermost end",
        },
        LineToFoldCase {
            folds: &[(0, 100), (10, 80), (20, 60), (30, 40)],
            line: 70,
            expected: Some((20, 60)),
            label: "deep between inner end and middle end",
        },
        LineToFoldCase {
            folds: &[(0, 100), (10, 80), (20, 60), (30, 40)],
            line: 99,
            expected: Some((0, 100)),
            label: "deep outer end",
        },
        LineToFoldCase {
            folds: &[(0, 100), (10, 80), (20, 60), (30, 40)],
            line: 100,
            expected: None,
            label: "deep past all",
        },
        // New fold contains existing: (12,5) then (10,20)
        LineToFoldCase {
            folds: &[(12, 5), (10, 20)],
            line: 14,
            expected: Some((12, 5)),
            label: "storage order inner first still innermost",
        },
        // Single-line fold (0, 1)
        LineToFoldCase {
            folds: &[(0, 1)],
            line: 0,
            expected: Some((0, 1)),
            label: "single line fold",
        },
    ];

    #[test]
    fn line_to_fold_scenarios() {
        for case in CASES {
            let folds = build_folds(case.folds);
            assert_line_to_fold(&folds, case.line, case.expected, case.label);
        }
    }

    #[test]
    fn line_to_fold_returns_copy() {
        let folds = build_folds(&[(10, 5)]);
        let a = folds.line_to_fold(12).unwrap();
        let b = folds.line_to_fold(12).unwrap();
        assert_eq!(a.start_line(), b.start_line());
        assert_eq!(a.count(), b.count());
    }

    #[test]
    fn line_to_fold_unfolded_still_maps() {
        let mut folds = Folds::new();
        assert!(folds.add(Fold::new(5, 3, true).unwrap()));
        let mut f = folds.line_to_fold(6).unwrap();
        f.set_folded(false);
        // Lookup does not consult folded flag.
        let found = folds.line_to_fold(6).unwrap();
        assert_eq!(found.start_line(), 5);
        assert_eq!(found.count(), 3);
        assert!(found.is_folded());
    }
}

mod visible_lines_tests {
    use super::super::{Fold, Folds};

    fn build_folds(ranges: &[(u32, u32)]) -> Folds {
        let mut folds = Folds::new();
        for &(start, count) in ranges {
            assert!(folds.add(Fold::new(start, count, true).unwrap()), "setup ({start}, {count})");
        }
        folds
    }

    fn visible_lines(folds: &Folds, from: u32, count: usize) -> Vec<u32> {
        folds.visible_lines_from(from).take(count).collect()
    }

    /// Folds `[(5, 3), (20, 4)]` (folded): headers 5 and 20 visible; 6–7 and 21–23 hidden.
    fn example_folds() -> Folds {
        build_folds(&[(5, 3), (20, 4)])
    }

    /// Outer `(10, 20)` = lines 10..29, inner `(12, 5)` = lines 12..16; both folded.
    fn nested_folds() -> Folds {
        build_folds(&[(10, 20), (12, 5)])
    }

    #[test]
    fn visible_lines_from_zero_two_folds() {
        let folds = example_folds();
        assert_eq!(
            visible_lines(&folds, 0, 10),
            vec![0, 1, 2, 3, 4, 5, 8, 9, 10, 11],
            "take(10): 0..4, header 5, skip 6–7, then 8.."
        );
        assert_eq!(
            visible_lines(&folds, 0, 20),
            vec![0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 24],
            "take(20): through header 20, skip 21–23, resume at 24"
        );
    }

    #[test]
    fn visible_lines_skips_hidden_start() {
        let folds = example_folds();
        // Line 6 is inside folded (5, 3); iterator should advance to 8.
        assert_eq!(visible_lines(&folds, 6, 5), vec![8, 9, 10, 11, 12]);
        assert_eq!(visible_lines(&folds, 7, 3), vec![8, 9, 10]);
        assert_eq!(visible_lines(&folds, 21, 4), vec![24, 25, 26, 27]);
    }

    #[test]
    fn visible_lines_fold_header_stays_visible() {
        let folds = example_folds();
        assert_eq!(visible_lines(&folds, 5, 4), vec![5, 8, 9, 10]);
        assert_eq!(visible_lines(&folds, 20, 4), vec![20, 24, 25, 26]);
    }

    #[test]
    fn visible_lines_no_folds_is_sequential() {
        let folds = Folds::new();
        assert_eq!(visible_lines(&folds, 0, 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(visible_lines(&folds, 3, 4), vec![3, 4, 5, 6]);
    }

    #[test]
    fn visible_lines_never_yields_hidden_body() {
        let folds = example_folds();
        let lines: Vec<u32> = folds.visible_lines_from(0).take(50).collect();
        for hidden in [6, 7, 21, 22, 23] {
            assert!(!lines.contains(&hidden), "hidden line {hidden} must not appear");
        }
        assert!(lines.contains(&5));
        assert!(lines.contains(&20));
    }

    #[test]
    fn visible_lines_single_fold() {
        // (10, 5): lines 10..14, body 11..14 hidden
        let folds = build_folds(&[(10, 5)]);
        assert_eq!(visible_lines(&folds, 0, 12), vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15]);
        assert_eq!(visible_lines(&folds, 12, 4), vec![15, 16, 17, 18]);
    }

    #[test]
    fn visible_lines_before_first_fold() {
        let folds = example_folds();
        assert_eq!(visible_lines(&folds, 3, 5), vec![3, 4, 5, 8, 9]);
    }

    #[test]
    fn visible_lines_between_folds() {
        let folds = example_folds();
        assert_eq!(visible_lines(&folds, 16, 6), vec![16, 17, 18, 19, 20, 24]);
    }

    #[test]
    fn next_visible_nth_line_no_folds() {
        let folds = Folds::new();
        assert_eq!(folds.next_visible_nth_line(0, 0), 0);
        assert_eq!(folds.next_visible_nth_line(0, 4), 4);
        assert_eq!(folds.next_visible_nth_line(3, 2), 5);
        assert_eq!(folds.next_visible_nth_line(3, 0), 3);
    }

    fn nth_visible_line(folds: &Folds, from: u32, n: u32) -> u32 {
        folds.visible_lines_from(from).nth(n as usize).unwrap()
    }

    #[test]
    fn next_visible_nth_line_plain_run_before_fold() {
        let folds = example_folds();
        assert_eq!(folds.next_visible_nth_line(0, 0), 0);
        assert_eq!(folds.next_visible_nth_line(0, 4), 4);
        assert_eq!(folds.next_visible_nth_line(0, 5), 5);
        assert_eq!(folds.next_visible_nth_line(4, 2), 8);
    }

    #[test]
    fn next_visible_nth_line_matches_iterator_from_visible_line() {
        let folds = example_folds();
        for (from, n) in [(0, 0), (0, 5), (0, 6), (4, 2), (5, 0), (5, 1), (16, 5), (20, 1)] {
            assert_eq!(
                folds.next_visible_nth_line(from, n),
                nth_visible_line(&folds, from, n),
                "from={from} n={n}"
            );
        }
    }

    #[test]
    fn next_visible_nth_line_from_hidden_line() {
        let folds = example_folds();
        // Lines 6–7 and 21–23 are hidden; snaps to the next visible line first.
        assert_eq!(folds.next_visible_nth_line(6, 0), 8);
        assert_eq!(folds.next_visible_nth_line(6, 1), 8);
        assert_eq!(folds.next_visible_nth_line(7, 0), 8);
        assert_eq!(folds.next_visible_nth_line(21, 0), 24);
        assert_eq!(folds.next_visible_nth_line(22, 2), 25);
    }

    #[test]
    fn next_visible_nth_line_fold_header_and_skip() {
        let folds = example_folds();
        assert_eq!(folds.next_visible_nth_line(5, 0), 5);
        assert_eq!(folds.next_visible_nth_line(5, 1), 8);
        assert_eq!(folds.next_visible_nth_line(20, 0), 20);
        assert_eq!(folds.next_visible_nth_line(20, 1), 24);
        assert_eq!(folds.next_visible_nth_line(16, 5), 24);
    }

    #[test]
    fn next_visible_nth_line_single_fold() {
        let folds = build_folds(&[(10, 5)]);
        assert_eq!(folds.next_visible_nth_line(9, 1), 10);
        assert_eq!(folds.next_visible_nth_line(10, 1), 15);
        assert_eq!(folds.next_visible_nth_line(12, 0), 15);
        // From a hidden line, `n` counts steps after the snap (see `n.saturating_sub(1)`).
        assert_eq!(folds.next_visible_nth_line(12, 3), 17);
        assert_eq!(folds.next_visible_nth_line(10, 0), nth_visible_line(&folds, 10, 0));
    }

    /// Last visible line at or before `from` (by source line), then `n` steps earlier.
    fn nth_previous_visible_line(folds: &Folds, from: u32, n: u32) -> u32 {
        let mut vis: Vec<u32> = Vec::new();
        for line in folds.visible_lines_from(0) {
            if line > from {
                break;
            }
            vis.push(line);
        }
        vis[vis.len() - 1 - (n as usize)]
    }

    #[test]
    fn previous_visible_nth_line_no_folds() {
        let folds = Folds::new();
        assert_eq!(folds.previous_visible_nth_line(0, 0), 0);
        assert_eq!(folds.previous_visible_nth_line(4, 0), 4);
        assert_eq!(folds.previous_visible_nth_line(4, 4), 0);
        assert_eq!(folds.previous_visible_nth_line(5, 2), 3);
        assert_eq!(folds.previous_visible_nth_line(5, 0), 5);
    }

    #[test]
    fn previous_visible_nth_line_plain_run_before_fold() {
        let folds = example_folds();
        assert_eq!(folds.previous_visible_nth_line(8, 0), 8);
        assert_eq!(folds.previous_visible_nth_line(8, 1), 5);
        assert_eq!(folds.previous_visible_nth_line(4, 0), 4);
        assert_eq!(folds.previous_visible_nth_line(4, 4), 0);
    }

    #[test]
    fn previous_visible_nth_line_matches_reference_from_visible_line() {
        let folds = example_folds();
        for (from, n) in [(8, 0), (8, 1), (8, 2), (5, 0), (5, 1), (24, 0), (24, 1), (20, 0)] {
            assert_eq!(
                folds.previous_visible_nth_line(from, n),
                nth_previous_visible_line(&folds, from, n),
                "from={from} n={n}"
            );
        }
    }

    #[test]
    fn previous_visible_nth_line_from_hidden_line() {
        let folds = example_folds();
        assert_eq!(folds.previous_visible_nth_line(6, 0), 5);
        assert_eq!(folds.previous_visible_nth_line(6, 1), 5);
        assert_eq!(folds.previous_visible_nth_line(7, 0), 5);
        assert_eq!(folds.previous_visible_nth_line(22, 0), 20);
        // From a hidden line, `n` counts steps after the snap (see `n.saturating_sub(1)`).
        assert_eq!(folds.previous_visible_nth_line(22, 2), 19);
    }

    #[test]
    fn previous_visible_nth_line_fold_header_and_skip() {
        let folds = example_folds();
        assert_eq!(folds.previous_visible_nth_line(5, 0), 5);
        assert_eq!(folds.previous_visible_nth_line(5, 1), 4);
        assert_eq!(folds.previous_visible_nth_line(20, 0), 20);
        assert_eq!(folds.previous_visible_nth_line(20, 1), 19);
        assert_eq!(folds.previous_visible_nth_line(24, 1), 20);
    }

    #[test]
    fn previous_visible_nth_line_single_fold() {
        let folds = build_folds(&[(10, 5)]);
        assert_eq!(folds.previous_visible_nth_line(15, 0), 15);
        assert_eq!(folds.previous_visible_nth_line(15, 1), 10);
        assert_eq!(folds.previous_visible_nth_line(12, 0), 10);
        assert_eq!(folds.previous_visible_nth_line(12, 1), 10);
        assert_eq!(folds.previous_visible_nth_line(10, 1), 9);
        assert_eq!(folds.previous_visible_nth_line(10, 0), nth_previous_visible_line(&folds, 10, 0));
    }

    #[test]
    fn previous_visible_nth_line_crosses_multiple_folds() {
        let folds = example_folds();
        // Visible: 0..=5, 8..=19, 20, 24..  — one call must skip both folded bodies.
        assert_eq!(folds.previous_visible_nth_line(25, 2), 20);
        assert_eq!(folds.previous_visible_nth_line(25, 15), nth_previous_visible_line(&folds, 25, 15));
        assert_eq!(folds.previous_visible_nth_line(25, 15), 5);
    }

    #[test]
    fn previous_visible_nth_line_at_document_start() {
        let folds = example_folds();
        assert_eq!(folds.previous_visible_nth_line(0, 0), 0);
        assert_eq!(folds.previous_visible_nth_line(0, 1), 0);
        assert_eq!(folds.previous_visible_nth_line(0, 100), 0);

        let folds = Folds::new();
        assert_eq!(folds.previous_visible_nth_line(0, 0), 0);
        assert_eq!(folds.previous_visible_nth_line(0, 5), 0);
    }

    #[test]
    fn previous_visible_nth_line_nested_outer_hides_inner() {
        let folds = nested_folds();
        // Outer folded: only line 10 visible inside the block; inner header/body are hidden.
        for hidden in [11, 12, 13, 14, 15, 16, 17, 28] {
            assert_eq!(
                folds.previous_visible_nth_line(hidden, 0),
                10,
                "line {hidden} should snap to outer header"
            );
        }
        assert_eq!(folds.previous_visible_nth_line(10, 0), 10);
        assert_eq!(folds.previous_visible_nth_line(10, 1), 9);
        assert_eq!(folds.previous_visible_nth_line(30, 0), 30);
    }

    #[test]
    fn nested_inner_added_before_outer() {
        // Inner fold added first, then adopted by the outer one: the outer fold must still hide it.
        let folds = build_folds(&[(12, 5), (10, 20)]);
        for hidden in [11, 12, 13, 16, 17, 29] {
            assert_eq!(
                folds.previous_visible_nth_line(hidden, 0),
                10,
                "line {hidden} should snap to outer header"
            );
        }
        assert_eq!(folds.visible_lines_from(12).next(), Some(30));
        assert_eq!(visible_lines(&folds, 8, 4), vec![8, 9, 10, 30]);
    }
}

mod document_folds_tests {
    use super::super::{Document, Fold};

    fn document(folds: &[(u32, u32)]) -> Document {
        let text: Vec<String> = (0..10).map(|i| i.to_string()).collect();
        let mut doc = Document::new(&text.join("\n"));
        for &(start, end) in folds {
            assert!(doc.folds_mut().add(Fold::new(start, end - start + 1, true).unwrap()));
        }
        doc
    }

    fn folds(doc: &Document) -> Vec<(u32, u32)> {
        doc.folds().folds().iter().map(|f| (f.start_line(), f.end_line())).collect()
    }

    #[test]
    fn line_inserted_before_moves_the_fold() {
        let mut doc = document(&[(2, 4)]);
        doc.replace(0, 0, "\n");
        assert_eq!(folds(&doc), vec![(3, 5)]);
    }

    #[test]
    fn line_inserted_at_header_start_moves_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let pos = doc.line_to_char(2);
        doc.replace(pos, pos, "x\n");
        assert_eq!(folds(&doc), vec![(3, 5)]);
    }

    #[test]
    fn lines_inserted_after_keep_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let pos = doc.line_to_char(5);
        doc.replace(pos, pos, "x\ny\n");
        assert_eq!(folds(&doc), vec![(2, 4)]);
    }

    #[test]
    fn line_inserted_inside_grows_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let pos = doc.line_end_position(3);
        doc.replace(pos, pos, "\n");
        assert_eq!(folds(&doc), vec![(2, 5)]);
    }

    #[test]
    fn line_removed_inside_shrinks_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let (start, end) = (doc.line_to_char(3), doc.line_to_char(4));
        doc.replace(start, end, "");
        assert_eq!(folds(&doc), vec![(2, 3)]);
    }

    #[test]
    fn lines_removed_before_move_the_fold_up() {
        let mut doc = document(&[(4, 6)]);
        let (start, end) = (doc.line_to_char(0), doc.line_to_char(2));
        doc.replace(start, end, "");
        assert_eq!(folds(&doc), vec![(2, 4)]);
    }

    #[test]
    fn header_joined_with_the_line_above_keeps_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let (start, end) = (doc.line_end_position(1), doc.line_to_char(2));
        doc.replace(start, end, "");
        assert_eq!(folds(&doc), vec![(1, 3)]);
    }

    #[test]
    fn deleted_header_removes_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let (start, end) = (doc.line_to_char(1), doc.line_to_char(3));
        doc.replace(start, end, "");
        assert_eq!(folds(&doc), vec![]);
    }

    #[test]
    fn deleted_body_removes_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let (start, end) = (doc.line_to_char(3), doc.line_to_char(5));
        doc.replace(start, end, "");
        assert_eq!(folds(&doc), vec![]);
    }

    #[test]
    fn deleted_end_cuts_the_fold() {
        let mut doc = document(&[(2, 4)]);
        let (start, end) = (doc.line_to_char(3) + 1, doc.line_to_char(6) + 1);
        doc.replace(start, end, "");
        assert_eq!(folds(&doc), vec![(2, 3)]);
    }

    #[test]
    fn nested_folds_move_together() {
        let mut doc = document(&[(1, 6), (2, 3)]);
        let pos = doc.line_to_char(2);
        doc.replace(pos, pos, "\n");
        assert_eq!(folds(&doc), vec![(1, 7), (3, 4)]);
    }

    #[test]
    fn edit_inside_one_line_keeps_the_folds() {
        let mut doc = document(&[(2, 4)]);
        let pos = doc.line_to_char(3);
        doc.replace(pos, pos + 1, "abc");
        assert_eq!(folds(&doc), vec![(2, 4)]);
    }

    #[test]
    fn crlf_line_removed_inside_shrinks_the_fold() {
        let text: Vec<String> = (0..10).map(|i| i.to_string()).collect();
        let mut doc = Document::new(&text.join("\r\n"));
        assert!(doc.folds_mut().add(Fold::new(2, 3, true).unwrap()));
        let (start, end) = (doc.line_to_char(3), doc.line_to_char(4));
        doc.replace(start, end, "");
        assert_eq!(folds(&doc), vec![(2, 3)]);
    }
}

#[test]
fn check_write_text() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.TypeText('XY')
        Screen.Paint('XY typed before abc')
        Screen.Assert(0x38F54E78C45F2DC2)
        Cursor.Assert(4,2)
        Keyboard.Press(Enter)
        Keyboard.Press(Tab)
        Keyboard.TypeText('Z')
        Screen.Paint('new line, tab, then Z before abc')
        Screen.Assert(0x872BEE4789E488E4)
        Cursor.Assert(7,3)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("abc\ndef", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_backspace_and_delete() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(End)
        Keyboard.Press(Backspace)
        Screen.Paint('c deleted')
        Screen.Assert(0xA0BA2C43220F049E)
        Cursor.Assert(4,2)
        Keyboard.Press(Delete)
        Screen.Paint('first two lines joined')
        Screen.Assert(0xB6C8B2E587DB5C7E)
        Cursor.Assert(4,2)
        Keyboard.Press(Down)
        Keyboard.Press(Home)
        Keyboard.Press(Backspace)
        Screen.Paint('all lines joined')
        Screen.Assert(0x91B19C4CD8EC24DE)
        Cursor.Assert(7,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("abc\ndef\nghi", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_delete_words() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+Right)
        Keyboard.Press(Ctrl+Delete)
        Screen.Paint('two deleted')
        Screen.Assert(0xD58702B0266D90F6)
        Cursor.Assert(6,2)
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+Backspace)
        Screen.Paint('three deleted')
        Screen.Assert(0x8A9F450308519AE4)
        Cursor.Assert(6,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("one two three", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_crlf_line_break() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(End)
        Keyboard.Press(Delete)
        Screen.Paint('the CRLF is deleted at once')
        Screen.Assert(0x5422859A30D65624)
        Cursor.Assert(4,2)
        Keyboard.Press(Enter)
        Screen.Paint('Enter inserts a CRLF')
        Screen.Assert(0x11A5B35C8EFD29E4)
        Cursor.Assert(2,3)
        Keyboard.Press(Left)
        Screen.Paint('one Left goes back over the CRLF')
        Screen.Assert(0x11A5B35C8EFD29E4)
        Cursor.Assert(4,2)
        Keyboard.Press(Right)
        Keyboard.Press(Backspace)
        Screen.Paint('one Backspace removes the CRLF')
        Screen.Assert(0x5422859A30D65624)
        Cursor.Assert(4,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("ab\r\ncd", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_overwrite_and_replace_selection() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Shift+Ctrl+Right)
        Keyboard.TypeText('bye ')
        Screen.Paint('selection replaced by bye')
        Screen.Assert(0xD14AD9C96E3AEB0C)
        Cursor.Assert(6,2)
        Keyboard.Press(Insert)
        Keyboard.TypeText('W')
        Screen.Paint('overwrite: w replaced by W')
        Screen.Assert(0xD1BFA590AE7E34EC)
        Cursor.Assert(7,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("hello world", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_indent_and_outdent() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Shift+Down)
        Keyboard.Press(Shift+Right)
        Keyboard.Press(Tab)
        Screen.Paint('first two lines indented, selection kept')
        Screen.Assert(0xAC04AEFAA85DF507)
        Cursor.Assert(7,3)
        Keyboard.Press(Shift+Tab)
        Screen.Paint('back to no indentation')
        Screen.Assert(0x6680168930FD4F57)
        Cursor.Assert(3,3)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("a\nb\nc", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_copy_cut_paste() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+C)
        Keyboard.Press(Ctrl+End)
        Keyboard.Press(Ctrl+Shift+V)
        Screen.Paint('first line copied and pasted at the end')
        Screen.Assert(0xED8FB3E70117A528)
        Cursor.Assert(2,4)
        Keyboard.Press(Ctrl+Home)
        Keyboard.Press(Ctrl+X)
        Screen.Paint('first line cut')
        Screen.Assert(0xED98C9AD75534016)
        Cursor.Assert(2,2)
        Keyboard.Press(Shift+End)
        Keyboard.Press(Ctrl+X)
        Keyboard.Press(Ctrl+End)
        Keyboard.Press(Ctrl+Shift+V)
        Screen.Paint('selection cut and pasted on the second line')
        Screen.Assert(0x249A6178AE8B43FE)
        Cursor.Assert(13,3)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("first\nsecond", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_multiple_carets() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Right)
        Keyboard.SetModifiers(Alt)
        Mouse.Click(3,3,left)
        Mouse.Click(3,4,left)
        Keyboard.SetModifiers(None)
        Keyboard.TypeText('-')
        Screen.Paint('- typed on every line')
        Screen.Assert(0x86BDAA19FEA74175)
        Cursor.Assert(4,4)
        Keyboard.Press(Ctrl+C)
        Keyboard.Press(Ctrl+Shift+V)
        Screen.Paint('every caret pasted its own line')
        Screen.Assert(0xFEBD8AC9F060B8D4)
        Cursor.Assert(7,4)
        Keyboard.Press(Backspace,4)
        Screen.Paint('back to the initial text')
        Screen.Assert(0x7473547AB4FFDDD4)
        Cursor.Assert(3,4)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("aa\nbb\ncc", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_show_spaces_and_tabs() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down,2)
        Keyboard.Press(End)
        Screen.Paint('dots for spaces, indentation guides for tabs and spaces, inner tab as arrow')
        Screen.Assert(0xF6CB365041BAD7E1)
        Cursor.Assert(16,4)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new(
                "fn a {\n\tif x {\n        y = 1;\n\n\t\tz\t= 2;\n\t}\n}",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::ShowSpaces | Flags::ShowTabs,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_keys_without_shortcut() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(End)
        Keyboard.Press(Shift+Backspace)
        Screen.Paint('Shift+Backspace works as Backspace')
        Screen.Assert(0x6BF58166C16B3E5B)
        Cursor.Assert(14,2)
        Keyboard.Press(Ctrl+Shift+Backspace)
        Screen.Paint('Ctrl+Shift+Backspace works as Ctrl+Backspace')
        Screen.Assert(0xAA243D0AFFB41EC8)
        Cursor.Assert(10,2)
        Keyboard.Press(Home)
        Keyboard.Press(Alt+Shift+Right)
        Keyboard.Press(Shift+Delete)
        Screen.Paint('Alt+Shift+Right selected o, Shift+Delete cut it')
        Screen.Assert(0xA447FEFE1E551D1F)
        Cursor.Assert(2,2)
        Keyboard.Press(Shift+Insert)
        Screen.Paint('Shift+Insert pasted o back')
        Screen.Assert(0xAA243D0AFFB41EC8)
        Cursor.Assert(3,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("one two three", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_tab_inserts_spaces() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(End)
        Keyboard.Press(Tab)
        Screen.Paint('two spaces up to the tab stop')
        Screen.Assert(0x7CAC6907CC7787FB)
        Cursor.Assert(6,2)
        Keyboard.Press(Backspace)
        Screen.Paint('one space deleted')
        Screen.Assert(0x91159EC9C5557473)
        Cursor.Assert(5,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("ab", layout!("x:0,y:0,w:100%,h:100%"), Flags::ShowSpaces));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_ctrl_v_paste() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Clipboard.SetText('xyz')
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+V)
        Screen.Paint('xyz pasted at once')
        Screen.Assert(0x32B94048051672F8)
        Cursor.Assert(7,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("ab", layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_blank_line_guides_with_word_wrap() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Z)
        Screen.Paint('the blank line keeps the guide with word wrap')
        Screen.Assert(0x14433BA685E1086C)
        Cursor.Assert(2,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new(
                "def func(x, y):\n    x = t\n\n    x = u",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::ShowSpaces | Flags::ShowTabs,
            ));
            w
        })
        .run()
        .unwrap();
}

fn fold_app_with(script: &str, flags: Flags) {
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(move || {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new("fn a() {\n    x\n    y\n}\nz", layout!("x:0,y:0,w:100%,h:100%"), flags));
            w
        })
        .run()
        .unwrap();
}

fn fold_app(script: &str) {
    fold_app_with(script, Flags::None);
}

#[test]
fn check_fold_by_indentation() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+F)
        Screen.Paint('the block is folded')
        Screen.Assert(0xAF49D879C81DE621)
        Cursor.Assert(2,2)
        Keyboard.Press(Down)
        Screen.Paint('down skips the hidden lines')
        Cursor.Assert(2,3)
        Keyboard.Press(Up)
        Keyboard.Press(Alt+F)
        Screen.Paint('the block is unfolded')
        Screen.Assert(0x510166230BC86469)
        Cursor.Assert(2,2)
    ";
    fold_app(script);
}

#[test]
fn check_fold_from_inside_block() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down,2)
        Keyboard.Press(Alt+F)
        Screen.Paint('folded from a body line, the caret moves to the header')
        Screen.Assert(0xAF49D879C81DE621)
        Cursor.Assert(10,2)
        Keyboard.Press(Right)
        Screen.Paint('right jumps over the hidden lines')
        Cursor.Assert(2,3)
        Keyboard.Press(Left)
        Cursor.Assert(10,2)
    ";
    fold_app(script);
}

#[test]
fn check_fold_opens_on_enter() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+F)
        Keyboard.Press(End)
        Keyboard.Press(Enter)
        Screen.Paint('enter on a folded header opens the fold')
        Screen.Assert(0xAECC6B9930F15AF9)
        Cursor.Assert(2,3)
    ";
    fold_app(script);
}

#[test]
fn check_fold_markers() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Screen.Paint('markers next to the line numbers')
        Screen.Assert(0xFC4C902BDF91A0CB)
        Cursor.Assert(6,2)
        Mouse.Click(4,2,left)
        Screen.Paint('click on the marker folds the block')
        Screen.Assert(0xB2E764F800662A60)
        Cursor.Assert(6,2)
        Mouse.Click(4,2,left)
        Screen.Paint('click again unfolds it')
        Screen.Assert(0xFC4C902BDF91A0CB)
        Mouse.DoubleClick(4,2,left)
        Screen.Paint('a double click on the marker folds it too')
        Screen.Assert(0xB2E764F800662A60)
    ";
    fold_app_with(script, Flags::ShowLineNumbers | Flags::ShowFoldMarkers);
}

#[test]
fn check_fold_markers_without_line_numbers() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+F)
        Screen.Paint('only the marker column')
        Screen.Assert(0x455FF2F7CB90112B)
        Cursor.Assert(4,2)
    ";
    fold_app_with(script, Flags::ShowFoldMarkers);
}

#[test]
fn check_fold_outer_block_over_folded_inner_block() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down)
        Keyboard.Press(Alt+F)
        Keyboard.Press(Down)
        Keyboard.Press(Alt+F)
        Screen.Paint('both inner blocks are folded')
        Screen.Assert(0xEBF39EC912FB9EF7)
        Keyboard.Press(Up,2)
        Keyboard.Press(Alt+F)
        Screen.Paint('the outer block is folded too')
        Screen.Assert(0xCB7A035E52A7D6D)
        Cursor.Assert(2,2)
        Keyboard.Press(Alt+F)
        Screen.Paint('the outer block is open, the first inner block stays folded')
        Screen.Assert(0x44AC3275A2FE5F88)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new(
                "def f():\n    if x:\n        y\n    if w:\n        v\nz",
                layout!("x:0,y:0,w:100%,h:100%"),
                Flags::None,
            ));
            w
        })
        .run()
        .unwrap();
}

fn lines_app(script: &str, text: &'static str) {
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(move || {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new(text, layout!("x:0,y:0,w:100%,h:100%"), Flags::None));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_move_lines() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down)
        Keyboard.Press(Right)
        Keyboard.Press(Alt+Down)
        Screen.Paint('b2 moved down')
        Screen.Assert(0xDC41412D67B6C2D0)
        Cursor.Assert(3,4)
        Keyboard.Press(Alt+Up,2)
        Screen.Paint('b2 moved up to the top')
        Screen.Assert(0x3B4667F6F0B6C2D0)
        Cursor.Assert(3,2)
        Keyboard.Press(Alt+Up)
        Screen.Paint('nothing above the first line')
        Screen.Assert(0x3B4667F6F0B6C2D0)
        Cursor.Assert(3,2)
    ";
    lines_app(script, "a1\nb2\nc3\nd4");
}

#[test]
fn check_move_lines_with_two_carets() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down)
        Mouse.Click(2,5,left)
        Keyboard.SetModifiers(Alt)
        Mouse.Click(2,3,left)
        Keyboard.SetModifiers(None)
        Keyboard.Press(Alt+Up)
        Screen.Paint('b2 and d4 moved up')
        Screen.Assert(0x4AFD023B502DD96)
        Cursor.Assert(2,2)
    ";
    lines_app(script, "a1\nb2\nc3\nd4\ne5");
}

#[test]
fn check_duplicate_lines() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Right)
        Keyboard.Press(Alt+Shift+Down)
        Screen.Paint('a1 duplicated down, the caret is on the copy')
        Screen.Assert(0x28803C9F6E86BFE0)
        Cursor.Assert(3,3)
        Keyboard.Press(Alt+Shift+Up)
        Screen.Paint('a1 duplicated up, the caret stays')
        Screen.Assert(0xC894AB224B9715D0)
        Cursor.Assert(3,3)
    ";
    lines_app(script, "a1\nb2");
}

#[test]
fn check_delete_lines() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down)
        Keyboard.Press(End)
        Keyboard.Press(Ctrl+Shift+K)
        Screen.Paint('b2 deleted')
        Screen.Assert(0xE9B1E622AD2683E0)
        Cursor.Assert(4,3)
        Keyboard.Press(Ctrl+End)
        Keyboard.Press(Ctrl+Shift+K)
        Screen.Paint('the last line deleted')
        Screen.Assert(0xCB8A4BCA410F7F90)
        Cursor.Assert(4,3)
    ";
    lines_app(script, "a1\nbb2\nc3\nd4");
}

#[test]
fn check_select_lines() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+L)
        Keyboard.Press(Ctrl+L)
        Keyboard.Press(Ctrl+X)
        Screen.Paint('two lines selected and cut')
        Screen.Assert(0xAEDB65EDDC4D4A90)
        Cursor.Assert(2,2)
    ";
    lines_app(script, "a1\nb2\nc3\nd4");
}

#[test]
fn check_select_next_occurrence() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+D)
        Keyboard.Press(Ctrl+D)
        Keyboard.Press(Ctrl+D)
        Keyboard.Press(Ctrl+D)
        Keyboard.TypeText('x')
        Screen.Paint('every foo replaced')
        Screen.Assert(0xC18A9D33724B31A1)
        Cursor.Assert(3,3)
    ";
    lines_app(script, "foo bar foo\nfoo");
}

#[test]
fn check_indent_and_outdent_lines_keys() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Right)
        Screen.Paint('the line is indented')
        Screen.Assert(0x4497BDF6143F9210)
        Cursor.Assert(6,2)
        Keyboard.Press(Alt+Left)
        Screen.Paint('the line is outdented')
        Screen.Assert(0xB202C1DE08ED0E90)
        Cursor.Assert(2,2)
    ";
    lines_app(script, "a1\nb2");
}

#[test]
fn check_toggle_comment() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down)
        Keyboard.Press(Shift+Down,3)
        Keyboard.Press(Ctrl+K)
        Screen.Paint('the body is commented, the blank line is skipped')
        Screen.Assert(0x13F9E8203F001CD8)
        Cursor.Assert(2,6)
        Keyboard.Press(Ctrl+K)
        Screen.Paint('the comments are removed')
        Screen.Assert(0x1A9EF3815DE74CD8)
        Cursor.Assert(2,6)
        Keyboard.Press(Ctrl+Home)
        Keyboard.Press(Ctrl+K)
        Screen.Paint('the first line is commented')
        Screen.Assert(0x9E88CE441949CD17)
        Cursor.Assert(5,2)
    ";
    lines_app(script, "fn a() {\n    x\n\n    y\n}");
}

#[test]
fn check_custom_shortcuts() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+D)
        Keyboard.TypeText('x')
        Screen.Paint('Ctrl+D is no longer bound')
        Screen.Assert(0x84B8548C97FC2C58)
        Cursor.Assert(3,2)
        Keyboard.Press(Backspace)
        Keyboard.Press(Ctrl+J)
        Keyboard.Press(Ctrl+J)
        Keyboard.TypeText('y')
        Screen.Paint('Ctrl+J selected both words')
        Screen.Assert(0xD657A1A85C5F4D12)
        Cursor.Assert(5,2)
        Keyboard.Press(Ctrl+K)
        Screen.Paint('the comment prefix is #')
        Screen.Assert(0xAE55A894F5FC9CF5)
        Cursor.Assert(7,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            let mut e = Editor::new("ab ab", layout!("x:0,y:0,w:100%,h:100%"), Flags::None);
            assert!(e.set_shortcut(Command::SelectNextOccurrence, "Ctrl+J"));
            assert!(!e.set_shortcut(Command::Copy, "Ctrl+NoSuchKey"));
            assert!(!e.set_shortcut(Command::Copy, "Ctrl+A+B"));
            assert_eq!(e.shortcut(Command::SelectNextOccurrence), "Ctrl+J");
            assert_eq!(e.shortcut(Command::Paste), "Ctrl+V | Shift+Insert | Ctrl+Shift+V");
            assert!(Editor::shortcut_commands().any(|c| c == Command::ToggleComment));
            e.set_line_comment("#");
            w.add(e);
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_block_comment_on_lines() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Shift+Down)
        Keyboard.Press(Shift+End)
        Keyboard.Press(Alt+Shift+A)
        Screen.Paint('two lines in one block comment')
        Screen.Assert(0x37BDB14C5D45D3FB)
        Cursor.Assert(4,3)
        Keyboard.Press(Alt+Shift+A)
        Screen.Paint('the block comment is removed')
        Screen.Assert(0xB500E63E686AD6D7)
        Cursor.Assert(4,3)
    ";
    lines_app(script, "a1\nb2\nc3");
}

#[test]
fn check_block_comment_with_carets() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+D)
        Keyboard.Press(Ctrl+D)
        Keyboard.Press(Ctrl+D)
        Keyboard.Press(Alt+Shift+A)
        Screen.Paint('each selection has its own comment')
        Screen.Assert(0x3D5E400ADC88F59B)
        Cursor.Assert(7,3)
        Keyboard.Press(Alt+Shift+A)
        Screen.Paint('all comments are removed')
        Screen.Assert(0xA442198065A2AA3)
        Cursor.Assert(4,3)
        Keyboard.Press(Escape)
        Keyboard.Press(Ctrl+End)
        Keyboard.Press(Alt+Shift+A)
        Keyboard.TypeText('x')
        Screen.Paint('empty comment, the caret is inside')
        Screen.Assert(0x7088A3FCEBFD1A4B)
        Cursor.Assert(8,3)
    ";
    lines_app(script, "ab ab\nab");
}

#[test]
fn check_custom_block_comment() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Shift+End)
        Keyboard.Press(Ctrl+J)
        Screen.Paint('html comment')
        Screen.Assert(0xB5DEBF41051E98C2)
        Cursor.Assert(18,2)
        Keyboard.Press(Ctrl+J)
        Screen.Paint('html comment removed')
        Screen.Assert(0x84F1EDDD39F7C6DD)
        Cursor.Assert(13,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            let mut e = Editor::new("<b>text</b>", layout!("x:0,y:0,w:100%,h:100%"), Flags::None);
            e.set_block_comment("<!--", "-->");
            assert!(e.set_shortcut(Command::ToggleBlockComment, "Ctrl+J"));
            w.add(e);
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_undo_redo_typing() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.TypeText('abc def')
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('the last word is undone')
        Screen.Assert(0xA20CB3179B6961B0)
        Cursor.Assert(5,2)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('the first word is undone')
        Screen.Assert(0x87E151555690DAF0)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+Y)
        Screen.Paint('the first word is back')
        Screen.Assert(0xA20CB3179B6961B0)
        Cursor.Assert(5,2)
        Keyboard.Press(Ctrl+Shift+Z)
        Screen.Paint('the last word is back')
        Screen.Assert(0x3DF1836C70840E3F)
        Cursor.Assert(9,2)
        Keyboard.Press(Backspace,3)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('the deletes are undone together')
        Screen.Assert(0x3DF1836C70840E3F)
        Cursor.Assert(9,2)
    ";
    lines_app(script, "");
}

#[test]
fn check_undo_line_commands() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Down)
        Keyboard.Press(Ctrl+Shift+K)
        Keyboard.Press(Ctrl+K)
        Screen.Paint('moved, deleted and commented')
        Screen.Assert(0x3F3D131E01B248B0)
        Cursor.Assert(5,3)
        Keyboard.Press(Ctrl+Z)
        Keyboard.Press(Ctrl+Z)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('the original text and caret')
        Screen.Assert(0x891911610DD6A1E0)
        Cursor.Assert(2,2)
        Keyboard.Press(Ctrl+Y,3)
        Screen.Paint('all three are redone')
        Screen.Assert(0x3F3D131E01B248B0)
        Cursor.Assert(5,3)
    ";
    lines_app(script, "a1\nb2\nc3");
}

#[test]
fn check_undo_with_carets() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+D)
        Keyboard.Press(Ctrl+D)
        Keyboard.TypeText('xyz')
        Screen.Paint('both words are replaced')
        Screen.Assert(0x8BA9CF1C29636796)
        Cursor.Assert(9,2)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('both words and selections are back')
        Screen.Assert(0x990FBEC7413369BA)
        Cursor.Assert(7,2)
        Keyboard.TypeText('q')
        Keyboard.Press(Ctrl+Y)
        Screen.Paint('a new edit clears redo')
        Screen.Assert(0x1DC4B0933EF70F12)
        Cursor.Assert(5,2)
    ";
    lines_app(script, "ab ab");
}

#[test]
fn check_undo_limit() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+Shift+K)
        Keyboard.Press(Ctrl+Shift+K)
        Keyboard.Press(Ctrl+Z)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('only the last delete is undone')
        Screen.Assert(0x168D3B96D326F090)
        Cursor.Assert(2,2)
    ";
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(|| {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            let mut e = Editor::new("a1\nb2\nc3", layout!("x:0,y:0,w:100%,h:100%"), Flags::None);
            e.set_undo_limit(1);
            w.add(e);
            w
        })
        .run()
        .unwrap();
}

fn wrap_indent_app(script: &str, flags: Flags) {
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(move || {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            w.add(Editor::new(
                "def f():\n    if x:\n        result = compute(first_arg, second_arg, third_arg)\n        return result",
                layout!("x:0,y:0,w:100%,h:100%"),
                flags,
            ));
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_wrap_without_indent() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Z)
        Screen.Paint('continuation rows start at column 0')
        Screen.Assert(0x8BF4B05FFBB1021A)
        Cursor.Assert(2,2)
    ";
    wrap_indent_app(script, Flags::None);
}

#[test]
fn check_wrap_indent() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Z)
        Screen.Paint('continuation rows keep the indentation')
        Screen.Assert(0x7740C183DDBAB21A)
        Cursor.Assert(2,2)
        Keyboard.Press(Down,3)
        Keyboard.Press(End)
        Screen.Paint('the caret is after the last char of the continuation row')
        Screen.Assert(0x7740C183DDBAB21A)
        Cursor.Assert(32,5)
        Keyboard.Press(Up)
        Screen.Paint('the caret moves up inside the same line')
        Screen.Assert(0x7740C183DDBAB21A)
        Cursor.Assert(32,4)
        Keyboard.Press(Home)
        Keyboard.Press(Shift+Down)
        Screen.Paint('the selection is painted on the shifted row')
        Screen.Assert(0xE73234840C3E0026)
        Cursor.Assert(10,5)
        Mouse.Click(12,5,left)
        Screen.Paint('a click on the continuation row')
        Screen.Assert(0x7740C183DDBAB21A)
        Cursor.Assert(12,5)
        Mouse.Click(3,5,left)
        Screen.Paint('a click in the indentation goes to the row start')
        Screen.Assert(0x7740C183DDBAB21A)
        Cursor.Assert(10,5)
        Keyboard.Press(Alt+Z)
        Screen.Paint('without wrap the line is one row')
        Screen.Assert(0x94FDA75DD202A2F)
        Cursor.Assert(37,4)
    ";
    wrap_indent_app(script, Flags::WrapIndent);
}

fn set_wrap_indent_app(script: &str, flags: Flags, indent: bool) {
    App::new()
        .size(Size::new(40, 10))
        .debug_script(script)
        .window(move || {
            let mut w = window!("Title,x:1,y:1,w:38,h:8");
            let mut e = Editor::new(
                "def f():\n    if x:\n        result = compute(first_arg, second_arg, third_arg)\n        return result",
                layout!("x:0,y:0,w:100%,h:100%"),
                flags,
            );
            e.set_wrap_indent(indent);
            w.add(e);
            w
        })
        .run()
        .unwrap();
}

#[test]
fn check_set_wrap_indent() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Z)
        Screen.Paint('set_wrap_indent(true) keeps the indentation')
        Screen.Assert(0x7740C183DDBAB21A)
        Cursor.Assert(2,2)
    ";
    set_wrap_indent_app(script, Flags::None, true);
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Z)
        Screen.Paint('set_wrap_indent(false) overrides the flag')
        Screen.Assert(0x8BF4B05FFBB1021A)
        Cursor.Assert(2,2)
    ";
    set_wrap_indent_app(script, Flags::WrapIndent, false);
}

#[test]
fn check_wrap_indent_guides() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Alt+Z)
        Screen.Paint('guides continue on the shifted row, without space dots')
        Screen.Assert(0xCACF1C455EBC7660)
        Cursor.Assert(2,2)
    ";
    set_wrap_indent_app(script, Flags::ShowTabs | Flags::ShowSpaces, true);
}

#[Window(events = EditorEvents, internal = true)]
struct PopupWin {
    editor: Handle<Editor>,
    suggestions: bool,
    changes: u32,
}

impl PopupWin {
    fn new(text: &str, suggestions: bool, height: u32) -> Self {
        let mut w = Self {
            base: window!("Title,x:1,y:1,w:38,h:10"),
            editor: Handle::None,
            suggestions,
            changes: 0,
        };
        let layout = LayoutBuilder::new().x(0).y(0).width(1.0).height(height).build();
        w.editor = w.add(Editor::new(text, layout, Flags::None));
        w
    }
}

impl EditorEvents for PopupWin {
    fn on_document_changed(&mut self, handle: Handle<Editor>) -> EventProcessStatus {
        self.changes += 1;
        let first = self.changes == 1;
        let suggestions = self.suggestions;
        if let Some(editor) = self.control_mut(handle) {
            if !suggestions {
                editor.show_info("fn compute(a: i32)\ncomputes a value");
            } else if first {
                editor.show_suggestions(&["println", "print", "panic", "push", "pop"]);
            }
        }
        EventProcessStatus::Processed
    }
}

fn popup_app(script: &str, text: &'static str, suggestions: bool, height: u32) {
    App::new()
        .size(Size::new(40, 12))
        .debug_script(script)
        .window(move || PopupWin::new(text, suggestions, height))
        .run()
        .unwrap();
}

#[test]
fn check_info_box() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Down,5)
        Keyboard.TypeText('x')
        Screen.Paint('the info box is above the caret')
        Screen.Assert(0x2DA7FE19250B445C)
        Cursor.Assert(3,7)
        Keyboard.Press(Right)
        Screen.Paint('a key closes the info box')
        Screen.Assert(0x1E0EE6F72B0D20B7)
        Cursor.Assert(4,7)
        Keyboard.Press(Ctrl+Home)
        Keyboard.TypeText('y')
        Screen.Paint('on the first line the info box is below the caret')
        Screen.Assert(0xDC55456DC13BE561)
        Cursor.Assert(3,2)
        Keyboard.Press(Escape)
        Screen.Paint('escape closes the info box')
        Screen.Assert(0x7EC1B2A34E617A72)
        Cursor.Assert(3,2)
        Keyboard.TypeText('z')
        Mouse.Click(20,6,left)
        Screen.Paint('a click closes the info box')
        Screen.Assert(0x1D86079AB967F18C)
        Cursor.Assert(4,6)
    ";
    popup_app(script, "l1\nl2\nl3\nl4\nl5\nl6", false, 8);
}

#[test]
fn check_suggestions() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.TypeText('p')
        Screen.Paint('all the items match p')
        Screen.Assert(0xFCF2CE412EA90382)
        Cursor.Assert(3,2)
        Keyboard.TypeText('r')
        Screen.Paint('only println and print match pr')
        Screen.Assert(0x9EDF2D29A0B3D38C)
        Cursor.Assert(4,2)
        Keyboard.Press(Down)
        Screen.Paint('print is selected')
        Screen.Assert(0x46A82ECBB16CFC9C)
        Cursor.Assert(4,2)
        Keyboard.Press(Enter)
        Screen.Paint('pr is replaced with print')
        Screen.Assert(0x250828889D2724F5)
        Cursor.Assert(7,2)
        Keyboard.Press(Ctrl+Z)
        Screen.Paint('undo restores pr')
        Screen.Assert(0x32A360DE74F3A156)
        Cursor.Assert(4,2)
        Keyboard.TypeText('x')
        Screen.Paint('the list stays closed')
        Screen.Assert(0xF640BEC500CACF1E)
        Cursor.Assert(5,2)
    ";
    popup_app(script, "", true, 8);
}

#[test]
fn check_suggestions_close() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.TypeText('p')
        Keyboard.Press(Escape)
        Screen.Paint('escape closes the list')
        Screen.Assert(0x8310F497E155A838)
        Cursor.Assert(3,2)
    ";
    popup_app(script, "", true, 8);
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.TypeText('p')
        Keyboard.TypeText('q')
        Screen.Paint('no item matches pq, the list is closed')
        Screen.Assert(0x533155CCA15A4445)
        Cursor.Assert(4,2)
    ";
    popup_app(script, "", true, 8);
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.TypeText('p')
        Keyboard.Press(Left)
        Screen.Paint('the caret left the word, the list is closed')
        Screen.Assert(0x8310F497E155A838)
        Cursor.Assert(2,2)
    ";
    popup_app(script, "", true, 8);
}

#[test]
fn check_suggestions_above_and_mouse() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+End)
        Keyboard.TypeText('p')
        Screen.Paint('at the bottom the list is above the caret')
        Screen.Assert(0x440DA5878FA7E687)
        Cursor.Assert(3,7)
        Mouse.Move(5,5)
        Screen.Paint('the mouse highlights panic')
        Screen.Assert(0x7D3E3F6C97C5B24F)
        Cursor.Assert(3,7)
        Mouse.Click(5,5,left)
        Screen.Paint('a click inserts panic')
        Screen.Assert(0xC42B4FFD9B44D7E1)
        Cursor.Assert(7,7)
    ";
    popup_app(script, "a1\na2\na3\na4\na5\n", true, 8);
}

#[test]
fn check_suggestions_scroll() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+End)
        Keyboard.TypeText('p')
        Keyboard.Press(Down,4)
        Screen.Paint('the list scrolls to pop')
        Screen.Assert(0xCDDB929978A1F46C)
        Cursor.Assert(3,7)
        Keyboard.Press(PageUp)
        Screen.Paint('page up goes back to println')
        Screen.Assert(0x440DA5878FA7E687)
        Cursor.Assert(3,7)
        Keyboard.Press(Tab)
        Screen.Paint('tab inserts println')
        Screen.Assert(0xE8809E98455ADBDB)
        Cursor.Assert(9,7)
    ";
    popup_app(script, "a1\na2\na3\na4\na5\n", true, 8);
}

#[Window(events = CommandBarEvents, commands = [Info, Suggest], internal = true)]
struct BothWin {
    editor: Handle<Editor>,
}

impl BothWin {
    fn new() -> Self {
        let mut w = Self {
            base: window!("Title,x:1,y:1,w:38,h:10"),
            editor: Handle::None,
        };
        w.editor = w.add(Editor::new("a1\na2\na3\na4\nab get", layout!("d:f"), Flags::None));
        w
    }
}

impl CommandBarEvents for BothWin {
    fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
        commandbar.set(key!("F1"), "Info", bothwin::Commands::Info);
        commandbar.set(key!("F2"), "Suggest", bothwin::Commands::Suggest);
    }

    fn on_event(&mut self, command_id: bothwin::Commands) {
        let handle = self.editor;
        if let Some(editor) = self.control_mut(handle) {
            match command_id {
                bothwin::Commands::Info => editor.show_info("info"),
                bothwin::Commands::Suggest => editor.show_suggestions(&["get_a", "get_b"]),
            }
        }
    }
}

#[test]
fn check_info_and_suggestions_are_exclusive() {
    let script = "
        { screen.visible = false }
        //Error.Disable(true)
        Keyboard.Press(Ctrl+End)
        Keyboard.Press(F2)
        Screen.Paint('only the list is visible')
        Screen.Assert(0xA40C68E141F2997)
        Cursor.Assert(8,6)
        Keyboard.Press(F1)
        Screen.Paint('the info box replaced the list')
        Screen.Assert(0xB98E583AAE21E092)
        Cursor.Assert(8,6)
        Keyboard.Press(F2)
        Screen.Paint('the list replaced the info box')
        Screen.Assert(0xA40C68E141F2997)
        Cursor.Assert(8,6)
    ";
    App::new()
        .size(Size::new(40, 12))
        .command_bar()
        .debug_script(script)
        .window(BothWin::new)
        .run()
        .unwrap();
}

mod suggestions_with_values_tests {
    use super::*;

    #[Window(events = CommandBarEvents, commands = [Suggest], internal = true)]
    struct ValuesWin {
        editor: Handle<Editor>,
    }

    impl ValuesWin {
        fn new() -> Self {
            let mut w = Self {
                base: window!("Title,x:1,y:1,w:38,h:10"),
                editor: Handle::None,
            };
            w.editor = w.add(Editor::new("", layout!("d:f"), Flags::None));
            w
        }
    }

    impl CommandBarEvents for ValuesWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F2"), "Suggest", valueswin::Commands::Suggest);
        }

        fn on_event(&mut self, _command_id: valueswin::Commands) {
            let handle = self.editor;
            if let Some(editor) = self.control_mut(handle) {
                editor.show_suggestions_with_values(&[("def", "def name():"), ("self", "self"), ("print", "print()")]);
            }
        }
    }

    #[test]
    fn check_suggestions_with_values() {
        let script = "
            { screen.visible = false }
            //Error.Disable(true)
            Keyboard.Press(F2)
            Screen.Paint('the values are shown next to the names')
            Screen.Assert(0x9860A85ED992EA8C)
            Cursor.Assert(2,2)
            Keyboard.Press(Enter)
            Screen.Paint('the value of def is inserted')
            Screen.Assert(0xCF3253319AC0839F)
            Cursor.Assert(13,2)
        ";
        App::new()
            .size(Size::new(40, 12))
            .command_bar()
            .debug_script(script)
            .window(ValuesWin::new)
            .run()
            .unwrap();
    }
}
