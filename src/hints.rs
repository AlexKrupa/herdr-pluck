use crate::model::{HintAssignment, MatchSpan};
use std::collections::HashMap;
use unicode_width::UnicodeWidthStr;

pub const MAX_HINT_WIDTH: usize = 2;
pub const MAX_HINT_CAPACITY: usize = KEYS.len() * KEYS.len();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hand {
    Left,
    Right,
}

/// A hint key on a QWERTY keyboard, typed with touch typing fingers.
#[derive(Debug, Clone, Copy)]
struct Key {
    letter: char,
    hand: Hand,
    /// 0 is the pinky, 3 is the index finger.
    finger: u8,
    /// Typing effort in half points: 2 is a home row key of a strong finger.
    cost: u8,
}

const fn key(letter: char, hand: Hand, finger: u8, cost: u8) -> Key {
    Key {
        letter,
        hand,
        finger,
        cost,
    }
}

/// QWERTY keys from the cheapest to the most expensive. Equal costs keep this order.
///
/// The costs favor the index, middle, and ring fingers, which are easy to use on a split keyboard.
/// `;` and `'` are not keys, because their place differs between keyboards.
const KEYS: [Key; 26] = [
    key('f', Hand::Left, 3, 2),
    key('d', Hand::Left, 2, 2),
    key('s', Hand::Left, 1, 2),
    key('j', Hand::Right, 3, 2),
    key('k', Hand::Right, 2, 2),
    key('l', Hand::Right, 1, 2),
    key('r', Hand::Left, 3, 4),
    key('e', Hand::Left, 2, 4),
    key('u', Hand::Right, 3, 4),
    key('i', Hand::Right, 2, 4),
    key('w', Hand::Left, 1, 6),
    key('o', Hand::Right, 1, 6),
    key('a', Hand::Left, 0, 6),
    key('g', Hand::Left, 3, 6),
    key('h', Hand::Right, 3, 6),
    key('v', Hand::Left, 3, 6),
    key('c', Hand::Left, 2, 6),
    key('m', Hand::Right, 3, 6),
    key('x', Hand::Left, 1, 8),
    key('t', Hand::Left, 3, 8),
    key('y', Hand::Right, 3, 8),
    key('n', Hand::Right, 3, 8),
    key('q', Hand::Left, 0, 10),
    key('p', Hand::Right, 0, 10),
    key('z', Hand::Left, 0, 10),
    key('b', Hand::Left, 3, 10),
];

/// Typing effort of a two-key hint in half points.
///
/// Two different keys under one finger cost more, because the finger must move between presses.
fn pair_cost(first: Key, second: Key) -> u8 {
    let keys = first.cost + second.cost;
    if first.hand != second.hand {
        return keys;
    }
    if first.letter == second.letter {
        keys + 1
    } else if first.finger == second.finger {
        keys + 6
    } else if first.finger < second.finger {
        keys - 1
    } else {
        keys
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HintAssignments {
    assignments: Vec<HintAssignment>,
}

impl HintAssignments {
    pub fn new(assignments: Vec<HintAssignment>) -> Self {
        Self { assignments }
    }

    pub fn is_empty(&self) -> bool {
        self.assignments.is_empty()
    }

    /// Returns the number of unique copied texts with assigned hints, not total occurrences.
    pub fn len(&self) -> usize {
        self.assignments.len()
    }

    /// Returns the fixed hint width in typed characters, not Unicode display columns.
    pub fn width(&self) -> Option<usize> {
        self.assignments
            .first()
            .map(|assignment| assignment.hint.chars().count())
    }

    pub fn assignments(&self) -> &[HintAssignment] {
        &self.assignments
    }

    pub fn into_assignments(self) -> Vec<HintAssignment> {
        self.assignments
    }

    pub fn assignment_for_hint(&self, hint: &str) -> Option<&HintAssignment> {
        self.assignments
            .iter()
            .find(|assignment| assignment.hint == hint)
    }

    pub fn copied_text_for_hint(&self, hint: &str) -> Option<&str> {
        self.assignments
            .iter()
            .find(|assignment| assignment.hint == hint)
            .map(|assignment| assignment.text.as_str())
    }

    pub fn valid_hints(&self) -> impl Iterator<Item = &str> {
        self.assignments
            .iter()
            .map(|assignment| assignment.hint.as_str())
    }
}

#[derive(Debug)]
struct AssignmentBuilder {
    text: String,
    occurrences: Vec<MatchSpan>,
}

/// Determines the appropriate fixed hint width for a number of unique copied texts.
pub fn hint_width(unique_match_count: usize) -> Option<usize> {
    match unique_match_count {
        0 => None,
        1..=26 => Some(1),
        _ => Some(MAX_HINT_WIDTH),
    }
}

/// Generates hints of the specified width, from the easiest to type to the hardest.
pub fn generate_hints(width: usize) -> Vec<String> {
    match width {
        1 => KEYS.iter().map(|key| key.letter.to_string()).collect(),
        2 => {
            let mut pairs: Vec<(Key, Key)> = KEYS
                .iter()
                .flat_map(|&first| KEYS.iter().map(move |&second| (first, second)))
                .collect();
            pairs.sort_by_key(|&(first, second)| {
                (first.hand != second.hand, pair_cost(first, second))
            });
            pairs
                .into_iter()
                .map(|(first, second)| format!("{}{}", first.letter, second.letter))
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Returns the Unicode display width of text in terminal columns.
pub fn display_width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

/// Assigns fixed-width hints to unique copied texts. The first text in caller order gets the
/// easiest hint.
///
/// Repeats of a text share its first hint and keep every occurrence. Unique texts past
/// `MAX_HINT_CAPACITY` get no hint.
pub fn assign_hints(matches: Vec<MatchSpan>) -> HintAssignments {
    if matches.is_empty() {
        return HintAssignments::new(Vec::new());
    }

    let mut by_text: HashMap<String, usize> = HashMap::new();
    let mut ordered: Vec<AssignmentBuilder> = Vec::new();

    for span in matches {
        if let Some(index) = by_text.get(&span.text).copied() {
            ordered[index].occurrences.push(span);
            continue;
        }

        if ordered.len() < MAX_HINT_CAPACITY {
            let index = ordered.len();
            by_text.insert(span.text.clone(), index);
            ordered.push(AssignmentBuilder {
                text: span.text.clone(),
                occurrences: vec![span],
            });
        }
    }

    let Some(width) = hint_width(ordered.len()) else {
        return HintAssignments::new(Vec::new());
    };

    let hints = generate_hints(width);
    let assignments = ordered
        .into_iter()
        .zip(hints)
        .map(|(builder, hint)| HintAssignment {
            hint,
            text: builder.text,
            occurrences: builder.occurrences,
        })
        .collect();

    HintAssignments::new(assignments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Test helper to create a MatchSpan with the specified text and position,
    /// using default pattern and priority.
    fn span(text: impl Into<String>, line: usize, start: usize) -> MatchSpan {
        let text = text.into();
        MatchSpan {
            line,
            start,
            end: start + text.len(),
            text,
            pattern: "test".to_string(),
            priority: 10,
        }
    }

    #[test]
    fn unsupported_hint_width_generates_no_hints() {
        assert!(generate_hints(0).is_empty());
        assert!(generate_hints(3).is_empty());
    }

    #[test]
    fn zero_matches_produce_empty_assignments() {
        let assignments = assign_hints(Vec::new());

        assert!(assignments.is_empty());
        assert_eq!(assignments.len(), 0);
        assert_eq!(assignments.width(), None);
    }

    fn hand_of(letter: char) -> Hand {
        KEYS.iter().find(|key| key.letter == letter).unwrap().hand
    }

    #[test]
    fn single_letter_hints_start_on_the_home_row() {
        let hints = generate_hints(1);

        assert_eq!(hints.len(), 26);
        assert_eq!(hints[..6], ["f", "d", "s", "j", "k", "l"]);
    }

    #[test]
    fn two_letter_hints_start_with_inward_rolls() {
        let hints = generate_hints(2);

        assert_eq!(hints[..6], ["df", "sf", "sd", "kj", "lj", "lk"]);
    }

    #[test]
    fn two_letter_hints_use_one_hand_before_both_hands() {
        let hints = generate_hints(2);
        let same_hand_count = hints
            .iter()
            .take_while(|hint| {
                let mut letters = hint.chars();
                hand_of(letters.next().unwrap()) == hand_of(letters.next().unwrap())
            })
            .count();

        assert_eq!(same_hand_count, 15 * 15 + 11 * 11);
        assert_eq!(
            hints.iter().collect::<HashSet<_>>().len(),
            MAX_HINT_CAPACITY
        );
    }

    #[test]
    fn two_different_keys_under_one_finger_rank_after_the_rolls_of_those_keys() {
        let hints = generate_hints(2);
        let rank = |hint: &str| {
            hints
                .iter()
                .position(|candidate| candidate == hint)
                .unwrap()
        };

        assert!(rank("fr") > rank("rd"));
        assert!(rank("de") > rank("ef"));
    }

    #[test]
    fn assignment_preserves_caller_provided_order() {
        let assignments = assign_hints(vec![
            span("zeta", 3, 0),
            span("alpha", 0, 0),
            span("middle", 2, 0),
        ]);
        let texts: Vec<&str> = assignments
            .assignments()
            .iter()
            .map(|assignment| assignment.text.as_str())
            .collect();

        assert_eq!(texts, vec!["zeta", "alpha", "middle"]);
        assert_eq!(assignments.assignments()[0].hint, "f");
        assert_eq!(assignments.assignments()[1].hint, "d");
        assert_eq!(assignments.assignments()[2].hint, "s");
    }

    #[test]
    fn duplicate_text_shares_hint_and_retains_occurrences() {
        let assignments = assign_hints(vec![
            span("foo", 0, 0),
            span("bar", 0, 4),
            span("foo", 1, 2),
        ]);

        assert_eq!(assignments.len(), 2);
        assert_eq!(assignments.assignments()[0].text, "foo");
        assert_eq!(assignments.assignments()[0].hint, "f");
        assert_eq!(assignments.assignments()[0].occurrences.len(), 2);
        assert_eq!(assignments.assignments()[1].text, "bar");
        assert_eq!(assignments.assignments()[1].hint, "d");
    }

    #[test]
    fn caps_unique_texts_at_two_character_capacity() {
        let matches: Vec<MatchSpan> = (0..700)
            .map(|index| span(format!("token-{index}"), index, 0))
            .collect();

        let assignments = assign_hints(matches);

        assert_eq!(assignments.len(), MAX_HINT_CAPACITY);
        assert_eq!(assignments.width(), Some(2));
        assert_eq!(assignments.assignments().first().unwrap().hint, "df");
        assert!(assignments
            .assignments()
            .iter()
            .all(|assignment| assignment.text != "token-676"));
    }

    #[test]
    fn duplicate_after_cap_is_retained_for_assigned_text() {
        let mut matches: Vec<MatchSpan> = (0..MAX_HINT_CAPACITY)
            .map(|index| span(format!("token-{index}"), index, 0))
            .collect();
        matches.push(span("beyond-cap", MAX_HINT_CAPACITY, 0));
        matches.push(span("token-0", MAX_HINT_CAPACITY + 1, 0));

        let assignments = assign_hints(matches);

        assert_eq!(assignments.len(), MAX_HINT_CAPACITY);
        assert_eq!(assignments.assignments()[0].text, "token-0");
        assert_eq!(assignments.assignments()[0].occurrences.len(), 2);
        assert!(assignments
            .assignments()
            .iter()
            .all(|assignment| assignment.text != "beyond-cap"));
    }

    #[test]
    fn lookup_returns_copied_text_for_exact_hint() {
        let assignments = assign_hints(vec![span("first text", 0, 0), span("second text", 0, 11)]);

        assert_eq!(assignments.copied_text_for_hint("f"), Some("first text"));
        assert_eq!(assignments.copied_text_for_hint("d"), Some("second text"));
        assert_eq!(assignments.copied_text_for_hint("x"), None);
    }

    #[test]
    fn lookup_works_for_two_character_hints() {
        let matches: Vec<MatchSpan> = (0..27)
            .map(|index| span(format!("token-{index}"), index, 0))
            .collect();

        let assignments = assign_hints(matches);

        assert_eq!(assignments.width(), Some(2));
        assert_eq!(assignments.copied_text_for_hint("df"), Some("token-0"));
        assert_eq!(assignments.copied_text_for_hint("sf"), Some("token-1"));
        assert_eq!(assignments.copied_text_for_hint("f"), None);
    }

    #[test]
    fn valid_hints_iterates_assigned_hints() {
        let assignments = assign_hints(vec![span("foo", 0, 0), span("bar", 0, 4)]);
        let hints: Vec<&str> = assignments.valid_hints().collect();

        assert_eq!(hints, vec!["f", "d"]);
    }

    #[test]
    fn display_width_uses_unicode_terminal_columns() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("é"), 1);
        assert_eq!(display_width("🔥"), 2);
    }
}
