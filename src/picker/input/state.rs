use super::PickerInputEvent;

/// Not in the hint alphabet, so it cannot start a hint.
const REVIEW_PREFIX: char = '\'';

/// Result of feeding one key into the fixed-width hint state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum InputDecision {
    Continue,
    Cancel,
    CopyHint(String),
    OpenHint(String),
    ReviewHint(String),
    InvalidHint,
}

/// Pure fixed-width hint buffer for picker input. A `'` before the first hint key requests a
/// review, which wins over an uppercase open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InputState {
    width: usize,
    buffer: String,
    open_requested: bool,
    review_requested: bool,
}

impl InputState {
    pub(crate) fn new(width: usize) -> Self {
        Self {
            width,
            buffer: String::new(),
            open_requested: false,
            review_requested: false,
        }
    }

    pub(crate) fn push(&mut self, event: PickerInputEvent, valid_hints: &[&str]) -> InputDecision {
        match event {
            PickerInputEvent::Escape | PickerInputEvent::CtrlC => InputDecision::Cancel,
            PickerInputEvent::Enter | PickerInputEvent::Other => InputDecision::Continue,
            PickerInputEvent::Char(ch) => {
                if self.width == 0 {
                    return InputDecision::Continue;
                }

                if ch == REVIEW_PREFIX && self.buffer.is_empty() {
                    self.review_requested = true;
                    return InputDecision::Continue;
                }
                self.open_requested |= ch.is_ascii_uppercase();
                self.buffer.push(ch.to_ascii_lowercase());
                if self.buffer.chars().count() < self.width {
                    return InputDecision::Continue;
                }

                let entered = std::mem::take(&mut self.buffer);
                let open = std::mem::take(&mut self.open_requested);
                let review = std::mem::take(&mut self.review_requested);
                if !valid_hints.iter().any(|hint| *hint == entered) {
                    InputDecision::InvalidHint
                } else if review {
                    InputDecision::ReviewHint(entered)
                } else if open {
                    InputDecision::OpenHint(entered)
                } else {
                    InputDecision::CopyHint(entered)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_one_character_hint_requests_copy() {
        let mut state = InputState::new(1);

        assert_eq!(
            state.push(PickerInputEvent::Char('a'), &["a"]),
            InputDecision::CopyHint("a".to_string())
        );
    }

    #[test]
    fn exact_two_character_hint_waits_for_full_width() {
        let mut state = InputState::new(2);

        assert_eq!(
            state.push(PickerInputEvent::Char('a'), &["as"]),
            InputDecision::Continue
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('s'), &["as"]),
            InputDecision::CopyHint("as".to_string())
        );
    }

    #[test]
    fn invalid_full_width_hint_clears_buffer() {
        let mut state = InputState::new(2);

        assert_eq!(
            state.push(PickerInputEvent::Char('a'), &["sd"]),
            InputDecision::Continue
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('x'), &["sd"]),
            InputDecision::InvalidHint
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('s'), &["sd"]),
            InputDecision::Continue
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('d'), &["sd"]),
            InputDecision::CopyHint("sd".to_string())
        );
    }

    #[test]
    fn uppercase_hint_requests_open() {
        let mut state = InputState::new(1);

        assert_eq!(
            state.push(PickerInputEvent::Char('A'), &["a"]),
            InputDecision::OpenHint("a".to_string())
        );
    }

    #[test]
    fn one_uppercase_char_makes_the_whole_hint_open() {
        let mut state = InputState::new(2);

        assert_eq!(
            state.push(PickerInputEvent::Char('a'), &["as"]),
            InputDecision::Continue
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('S'), &["as"]),
            InputDecision::OpenHint("as".to_string())
        );
    }

    #[test]
    fn invalid_hint_clears_the_open_flag() {
        let mut state = InputState::new(2);

        assert_eq!(
            state.push(PickerInputEvent::Char('A'), &["as"]),
            InputDecision::Continue
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('x'), &["as"]),
            InputDecision::InvalidHint
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('a'), &["as"]),
            InputDecision::Continue
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('s'), &["as"]),
            InputDecision::CopyHint("as".to_string())
        );
    }

    #[test]
    fn quote_prefix_requests_review() {
        let mut state = InputState::new(1);

        assert_eq!(
            state.push(PickerInputEvent::Char('\''), &["a"]),
            InputDecision::Continue
        );
        assert_eq!(
            state.push(PickerInputEvent::Char('a'), &["a"]),
            InputDecision::ReviewHint("a".to_string())
        );
    }

    #[test]
    fn quote_prefix_wins_over_uppercase() {
        let mut state = InputState::new(2);

        state.push(PickerInputEvent::Char('\''), &["as"]);
        state.push(PickerInputEvent::Char('A'), &["as"]);

        assert_eq!(
            state.push(PickerInputEvent::Char('s'), &["as"]),
            InputDecision::ReviewHint("as".to_string())
        );
    }

    #[test]
    fn quote_inside_a_hint_makes_it_invalid() {
        let mut state = InputState::new(2);

        state.push(PickerInputEvent::Char('a'), &["as"]);

        assert_eq!(
            state.push(PickerInputEvent::Char('\''), &["as"]),
            InputDecision::InvalidHint
        );
    }

    #[test]
    fn invalid_hint_clears_the_review_flag() {
        let mut state = InputState::new(1);

        state.push(PickerInputEvent::Char('\''), &["a"]);
        state.push(PickerInputEvent::Char('x'), &["a"]);

        assert_eq!(
            state.push(PickerInputEvent::Char('a'), &["a"]),
            InputDecision::CopyHint("a".to_string())
        );
    }

    #[test]
    fn escape_and_ctrl_c_cancel() {
        let mut state = InputState::new(1);
        assert_eq!(
            state.push(PickerInputEvent::Escape, &[]),
            InputDecision::Cancel
        );
        assert_eq!(
            state.push(PickerInputEvent::CtrlC, &[]),
            InputDecision::Cancel
        );
    }

    #[test]
    fn enter_is_ignored() {
        let mut state = InputState::new(1);
        assert_eq!(
            state.push(PickerInputEvent::Enter, &["a"]),
            InputDecision::Continue
        );
    }
}
