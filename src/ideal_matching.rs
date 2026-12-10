//! Functions created for a very specific matching pattern, and
//! in theory, represents the ideal matching behvaior for that
//! pattern.
//!
//!

/// patther: `u`
/// matched repeatedly
pub fn single_u(str: &str) -> Vec<&str> {
    let mut chars = str.chars();
    let mut result = Vec::new();

    let mut index = 0usize;

    while let Some(c) = chars.next() {
        if c == 'u' {
            result.push(&str[index..index + c.len_utf8()]);
        }

        index += c.len_utf8();
    }

    result
}

#[test]
fn single_u_test() {
    let input = "the quick brown fox jumps over the lazy dog";
    let result = single_u(input);
    assert_eq!(result, vec!["u", "u"]);
}

pub fn double_u(str: &str) -> Vec<&str> {
    let mut chars = str.chars();
    let mut result = Vec::new();

    let mut peek = if let Some(c) = chars.next() {
        c
    } else {
        return result;
    };

    let mut index = 0usize;

    while let Some(c) = chars.next() {
        if peek == 'u' && c == 'u' {
            let shift = peek.len_utf8() + c.len_utf8();
            result.push(&str[index..index + shift]);
            index += shift;
            peek = if let Some(c) = chars.next() {
                c
            } else {
                return result;
            };
        } else {
            index += peek.len_utf8();
            peek = c;
        }
    }

    result
}

#[test]
fn double_u_test() {
    let input = "the quuick brown fox jumps over the lazy dog";
    let result = double_u(input);
    assert_eq!(result, vec!["uu"]);
}

// uui
pub fn double_u_one_i(str: &str) -> Vec<&str> {
    let mut chars = str.chars();
    let mut result = Vec::new();

    let mut peek = if let Some(c) = chars.next() {
        c
    } else {
        return result;
    };

    let mut index = 0usize;

    while let Some(c) = chars.next() {
        if peek == 'u' && c == 'u' {
            let shift = peek.len_utf8() + c.len_utf8();
            result.push(&str[index..index + shift]);
            index += shift;
            peek = if let Some(c) = chars.next() {
                c
            } else {
                return result;
            };
        } else {
            index += peek.len_utf8();
            peek = c;
        }
    }

    result
}

#[test]
fn double_u_one_i_test() {
    let input = "the quuick brown fox jumps over the lazy dog";
    let result = double_u_one_i(input);
    assert_eq!(result, vec!["uui"]);
}

/// \w+
pub fn repeat_alphanumeric(str: String) -> Vec<String> {
    // keep the String for backwards compatibility
    let mut chars = str.chars();
    let mut result = Vec::<String>::new();
    let mut index = 0usize;

    let mut chars = str.chars();

    let mut first_alphanumeric = loop {
        if let Some(c) = chars.next() {
            let breaking = (c, index);
            index += c.len_utf8();
            if c.is_alphanumeric() {
                break breaking;
            }
        } else {
            return result;
        }
    };
    while let Some(c) = chars.next() {
        if c.is_alphanumeric() {
            index += c.len_utf8();
            continue;
        } else {
            result.push(str[first_alphanumeric.1..index].to_string());
            index += c.len_utf8();
            first_alphanumeric = loop {
                if let Some(c) = chars.next() {
                    let breaking = (c, index);
                    index += c.len_utf8();
                    if c.is_alphanumeric() {
                        break breaking;
                    }
                } else {
                    return result;
                }
            };
        }
    }

    result.push(str[first_alphanumeric.1..index].to_string());

    result
}

#[test]
fn repeat_alphanumeric_test() {
    let search_str = "the quick brown fox jumps over the lazy dog";
    let result = repeat_alphanumeric(search_str.to_string());

    #[rustfmt::skip]
    assert_eq!(result, vec![
        "the".to_string(), "quick".to_string(), "brown".to_string(), 
        "fox".to_string(), "jumps".to_string(), "over".to_string(), 
        "the".to_string(), "lazy".to_string(), "dog".to_string()
    ]);
}

/// \w\w\w\s
pub fn three_w_one_s(str: &str) -> Vec<&str> {
    let mut result = Vec::<&str>::new();

    let mut chars = str.chars();

    let mut peek: [char; 4] = [' '; 4];

    for i in 0usize..4 {
        if let Some(s) = chars.next() {
            peek[i] = s;
        } else {
            return result;
        }
    }

    let mut index = 0usize;

    loop {
        let matches = peek[0].is_alphanumeric()
            && peek[1].is_alphanumeric()
            && peek[2].is_alphanumeric()
            && peek[3].is_whitespace();
        // if match push and reinit the peek otherwise rotate peeks
        if matches {
            //
            let shift =
                peek[0].len_utf8() + peek[1].len_utf8() + peek[2].len_utf8() + peek[3].len_utf8();
            result.push(&str[index..(index + shift)]);
            for i in 0usize..4 {
                if let Some(s) = chars.next() {
                    peek[i] = s;
                } else {
                    return result;
                }
            }
            index += shift;
        } else {
            // rotate peeks
            if let Some(s) = chars.next() {
                index += peek[0].len_utf8();
                peek = [peek[1], peek[2], peek[3], s]
            } else {
                return result;
            }
        }
    }
}

#[test]
fn three_w_one_s_test() {
    let search_str = "the quick brown fox jumps over the lazy dog";
    let result = three_w_one_s(search_str);

    #[rustfmt::skip]
    assert_eq!(result, vec![
        "the ", "ick ", "own ", 
        "fox ", "mps ", "ver ", 
        "the ", "azy "
    ]);
}

// \w.\w
pub fn dot(str: &str) -> Vec<&str> {
    let mut result = Vec::<&str>::new();

    let mut chars = str.chars();

    let mut peek: [char; 3] = [' '; 3];

    for i in 0usize..3 {
        if let Some(s) = chars.next() {
            peek[i] = s;
        } else {
            return result;
        }
    }

    let mut index = 0usize;

    loop {
        let matches = peek[0].is_alphanumeric() && (true) && peek[2].is_alphanumeric();
        // if match push and reinit the peek otherwise rotate peeks
        if matches {
            let shift = peek[0].len_utf8() + peek[1].len_utf8() + peek[2].len_utf8();
            result.push(&str[index..(index + shift)]);
            for i in 0usize..3 {
                if let Some(s) = chars.next() {
                    peek[i] = s;
                } else {
                    return result;
                }
            }
            index += shift;
        } else {
            // rotate peeks
            if let Some(s) = chars.next() {
                index += peek[0].len_utf8();
                peek = [peek[1], peek[2], s]
            } else {
                return result;
            }
        }
    }
}

#[test]
fn dot_test() {
    let search_str = "the quick brown fox jumps over the lazy dog";
    let result = dot(search_str);
    assert_eq!(
        result,
        vec![
            "the", "qui", "k b", "row", "n f", "x j", "ump", "s o", "ver", "the", "laz", "y d"
        ]
    );
}

// a|b
pub fn single_charechter_alternate(str: &str) -> Vec<&str> {
    let mut result = Vec::<&str>::new();
    let mut chars = str.chars();

    let mut index = 0;

    while let Some(c) = chars.next() {
        let len = c.len_utf8();
        if c == 'a' || c == 'b' {
            result.push(&str[index..index + len]);
        }

        index += len;
    }

    result
}

#[test]
fn single_charechter_alternate_test() {
    let search_str = "the quick brown fox jumps over the lazy dog";
    let result = single_charechter_alternate(search_str);
    assert_eq!(result, vec!["b", "a"])
}

// (?:xy|z)
pub fn non_capturing_alternate(str: &str) -> Vec<&str> {
    let mut result = Vec::<&str>::new();
    let mut chars = str.chars();

    let mut index = 0usize;

    let mut peek_min = [{
        if let Some(s) = chars.next() {
            s
        } else {
            return result;
        }
    }; 1];

    while let Some(c) = chars.next() {
        let len = c.len_utf8();
        if peek_min[0] == 'x' && c == 'y' {
            let shift = index + peek_min[0].len_utf8() + len;
            result.push(&str[index..shift]);
            index = shift;
            peek_min = [{
                if let Some(s) = chars.next() {
                    s
                } else {
                    return result;
                }
            }; 1];
        } else if peek_min[0] == 'z' {
            let shift = index + peek_min[0].len_utf8();
            result.push(&str[index..shift]);
            index = shift;
            peek_min[0] = c;
        } else {
            index += peek_min[0].len_utf8();
            peek_min[0] = c;
        }
    }

    result
}

#[test]
fn non_capturing_alternate_test() {
    let search_str = "xyzzy";
    let result = non_capturing_alternate(search_str);
    assert_eq!(result, vec!["xy", "z", "z"]);
}

/// (/d+)-(\d+)-(\d+)
/// for 123-456-789 it will return ("123-456-789", ["123", "456", "789"])
fn capturing_group_complix(str: &str) -> Vec<(&str, [&str; 3])> {
    panic!("not implemented");
}

/// (c)de
/// for "abcdefg" it will return vec![("cde", "c")]
fn capturing_group(str: &str) -> Vec<(&str, [&str; 1])> {
    let mut result = Vec::<(&str, [&str; 1])>::new();
    let mut chars = str.chars();
    let mut index = 0usize;

    let mut peek_min: [char; 3] = Default::default();

    for i in 0usize..3 {
        if let Some(s) = chars.next() {
            peek_min[i] = s;
        } else {
            return result;
        }
    }

    loop {
        let matches = peek_min[0] == 'c' && peek_min[1] == 'd' && peek_min[2] == 'e';
        if matches {
            let shift =
                index + peek_min[0].len_utf8() + peek_min[1].len_utf8() + peek_min[2].len_utf8();
            let capture_range = index..index + peek_min[0].len_utf8();
            result.push((&str[index..shift], [&str[capture_range]]));
            for i in 0usize..3 {
                if let Some(s) = chars.next() {
                    peek_min[i] = s;
                } else {
                    return result;
                }
            }
            index = shift;
        } else {
            index += peek_min[0].len_utf8();
            let c = if let Some(s) = chars.next() {
                s
            } else {
                return result;
            };
            peek_min = [peek_min[1], peek_min[2], c];
        }
    }

    result
}

#[test]
fn capturing_group_test() {
    let search_str = "abcdefg";
    let result = capturing_group(search_str);
    assert_eq!(result, vec!(("cde", ["c"])));
}

pub mod pointer_ideal_matching {
    use crate::peakable_iterator::{OpResult, PeakableIterator};

    #[derive(Debug, PartialEq)]
    pub struct MatchResult<'haystack, C> {
        pub entire_match: &'haystack str,
        pub captures: C,
    }

    #[test]
    fn match_el_test() {
        let search = "hello woeld";
        let result = many_matches_el(search);
        assert_eq!(result, vec!["el", "el"]);
    }

    pub fn many_matches_el<'haystack>(search: &'haystack str) -> Vec<&'haystack str> {
        let pattern = "el";
        let pattern_bytes = pattern.as_bytes();
        let mut result: Vec<&str> = Vec::new();

        let mut chars = PeakableIterator::new(search);

        // to search for `el` in `hello woeld`:

        // advance the peek 2 letters `peek`
        match chars.peek(pattern.len()) {
            OpResult::Success => {}
            OpResult::Failed => {
                return result;
            }
        }

        loop {
            if chars.compare_peeked(pattern_bytes) {
                // if one match is needed, return the result
                result.push(chars.get_str_from_next_to_peek());

                // if more that one match is needed:
                chars.set_next_to_peek();
                match chars.peek(pattern.len()) {
                    OpResult::Success => {}
                    OpResult::Failed => {
                        return result;
                    }
                }
            } else {
                match chars.shift_iterator_forward() {
                    OpResult::Success => {}
                    OpResult::Failed => {
                        return result;
                    }
                }
            }
        }
    }

    #[test]
    fn match_on_repeat_test() {
        let search = "1___2  1__2   1____2";
        let result = many_on_repeat(search);
        assert_eq!(result, vec!["1__2", "1____2"]);
    }
    /// capture year `date(\d)*-`
    /// for a pattern like: `date2026-11-22`
    /// will capture only `2026`
    pub fn basic_capture_group<'haystack>(
        search: &'haystack str,
    ) -> Vec<MatchResult<'haystack, &'haystack str>> {
        let first_pattern = "date";
        let pattern_bytes = first_pattern.as_bytes();

        let mut result = Vec::<MatchResult<'haystack, &'haystack str>>::new();

        let mut chars = PeakableIterator::new(search);

        match chars.peek(pattern_bytes.len()) {
            OpResult::Success => {}
            OpResult::Failed => {
                return result;
            }
        }

        'main: loop {
            if chars.compare_peeked(pattern_bytes) {
                // second pattern: `(\d)*`
                let capture_2 = 'all_captures: {
                    Some((
                        'second_capture: {
                            let point = chars.peek_shift + chars.peek_len;
                            match chars.shift_peek(1) {
                                OpResult::Success => {}
                                OpResult::Failed => {
                                    return result;
                                }
                            }
                            'sup: loop {
                                if !(b'0'..=b'9').contains(chars.view_first_peeked_byte()) {
                                    chars.reset_peek();
                                    break 'sup;
                                }
                                if let OpResult::Failed = chars.shift_peek(1) {
                                    break 'sup;
                                }
                            }
                            chars.get_str_from_point_to_peek(point)
                        },
                        'third_capture: {
                            let pattern = "-";
                            let pattern_bytes = pattern.as_bytes();
                            match chars.shift_peek(pattern_bytes.len()) {
                                OpResult::Success => {}
                                OpResult::Failed => {
                                    return result;
                                }
                            }

                            if !chars.compare_peeked(pattern_bytes) {
                                break 'all_captures None;
                            }
                        },
                    ))
                };

                if let Some((year, _)) = capture_2 {
                    result.push(MatchResult {
                        entire_match: chars.get_str_from_next_to_peek(),
                        captures: year,
                    });
                    chars.set_next_to_peek();
                    match chars.peek(pattern_bytes.len()) {
                        OpResult::Success => {}
                        OpResult::Failed => return result,
                    }
                } else {
                    match chars.reset_and_start_new_peek(pattern_bytes.len()) {
                        OpResult::Success => {}
                        OpResult::Failed => return result,
                    }
                    match chars.shift_iterator_forward() {
                        OpResult::Success => {}
                        OpResult::Failed => return result,
                    }
                }
            } else {
                match chars.shift_iterator_forward() {
                    OpResult::Success => {}
                    OpResult::Failed => {
                        return result;
                    }
                }
            }
        }

        panic!("should be unreachable");
    }

    #[test]
    fn basic_capture_group_test() {
        let search = "date2026-11-22";
        let result = basic_capture_group(search);
        assert_eq!(
            result,
            vec![MatchResult {
                entire_match: "date2026-",
                captures: "2026",
            }]
        );
    }

    /// capture year `(date)(\d)*-`
    /// for a pattern like: `date2026-11-22`
    /// will capture only ("date", "2026")`
    pub fn first_capture_group<'haystack>(
        search: &'haystack str,
    ) -> Vec<MatchResult<'haystack, (&'haystack str, &'haystack str)>> {
        let first_pattern = "date";
        let pattern_bytes = first_pattern.as_bytes();

        let mut result = Vec::<MatchResult<'haystack, (&'haystack str, &'haystack str)>>::new();

        let mut chars = PeakableIterator::new(search);

        let mut point = chars.peek_shift + chars.peek_len;
        match chars.peek(pattern_bytes.len()) {
            OpResult::Success => {}
            OpResult::Failed => {
                return result;
            }
        }

        'main: loop {
            if chars.compare_peeked(pattern_bytes) {
                let capture_1 = chars.get_str_from_point_to_peek(point);
                // second pattern: `(\d)*`
                let capture_2 = 'all_captures: {
                    Some((
                        'second_capture: {
                            let point = chars.peek_shift + chars.peek_len;
                            match chars.shift_peek(1) {
                                OpResult::Success => {}
                                OpResult::Failed => {
                                    return result;
                                }
                            }
                            'sup: loop {
                                if !(b'0'..=b'9').contains(chars.view_first_peeked_byte()) {
                                    chars.reset_peek();
                                    break 'sup;
                                }
                                if let OpResult::Failed = chars.shift_peek(1) {
                                    break 'sup;
                                }
                            }
                            chars.get_str_from_point_to_peek(point)
                        },
                        'third_capture: {
                            let pattern = "-";
                            let pattern_bytes = pattern.as_bytes();
                            match chars.shift_peek(pattern_bytes.len()) {
                                OpResult::Success => {}
                                OpResult::Failed => {
                                    return result;
                                }
                            }

                            if !chars.compare_peeked(pattern_bytes) {
                                break 'all_captures None;
                            }
                        },
                    ))
                };

                if let Some((year, _)) = capture_2 {
                    result.push(MatchResult {
                        entire_match: chars.get_str_from_next_to_peek(),
                        captures: (capture_1, year),
                    });
                    chars.set_next_to_peek();
                    match chars.peek(pattern_bytes.len()) {
                        OpResult::Success => {}
                        OpResult::Failed => return result,
                    }
                } else {
                    match chars.reset_and_start_new_peek(pattern_bytes.len()) {
                        OpResult::Success => {}
                        OpResult::Failed => return result,
                    }
                    match chars.shift_iterator_forward() {
                        OpResult::Success => {}
                        OpResult::Failed => return result,
                    }
                }
            } else {
                match chars.shift_iterator_forward() {
                    OpResult::Success => {}
                    OpResult::Failed => {
                        return result;
                    }
                }
                // I don't think this does anything
                point = chars.peek_shift + chars.peek_len;
            }
        }

        panic!("should be unreachable");
    }

    #[test]
    fn first_capture_group_test() {
        let search = "date2026-11-22";
        let result = first_capture_group(search);
        assert_eq!(
            result,
            vec![MatchResult {
                entire_match: "date2026-",
                captures: ("date", "2026"),
            }]
        );
    }

    /// `1(__)*2`
    pub fn many_on_repeat(search: &str) -> Vec<&str> {
        let first_pattern = "1";
        let pattern_bytes = first_pattern.as_bytes();

        let mut result = Vec::<&str>::new();

        let mut chars = PeakableIterator::new(search);

        match chars.peek(pattern_bytes.len()) {
            OpResult::Success => {}
            OpResult::Failed => {
                return result;
            }
        }

        'main: loop {
            if chars.compare_peeked(pattern_bytes) {
                // second pattern: `(__)*`
                let inner_result = 'inner: {
                    {
                        let pattern = "__";
                        let pattern_bytes = pattern.as_bytes();

                        match chars.shift_peek(pattern_bytes.len()) {
                            OpResult::Success => {}
                            OpResult::Failed => {
                                return result;
                            }
                        }

                        'sub: loop {
                            if chars.compare_peeked(pattern_bytes) {
                                match chars.shift_peek(pattern_bytes.len()) {
                                    OpResult::Success => {}
                                    OpResult::Failed => break 'sub,
                                }
                            } else {
                                // Drop the failed `__` and keep the text matched so far.
                                chars.reset_peek();
                                break;
                            }
                        }
                    };
                    // third pattern
                    {
                        let pattern = "2";
                        let pattern_bytes = pattern.as_bytes();
                        match chars.shift_peek(pattern_bytes.len()) {
                            OpResult::Success => {}
                            OpResult::Failed => {
                                return result;
                            }
                        }

                        if !chars.compare_peeked(pattern_bytes) {
                            break 'inner false;
                        }
                    };
                    true
                };

                if inner_result {
                    // if one match is needed, return the result
                    // if more that one match is needed:
                    result.push(chars.get_str_from_next_to_peek());
                    chars.set_next_to_peek();
                    match chars.peek(pattern_bytes.len()) {
                        OpResult::Success => {}
                        OpResult::Failed => {
                            return result;
                        }
                    }
                } else {
                    chars.reset_peek();
                    chars.reset_shift_peek();
                    match chars.peek(pattern_bytes.len()) {
                        OpResult::Success => {}
                        OpResult::Failed => {
                            return result;
                        }
                    }
                    match chars.shift_iterator_forward() {
                        OpResult::Success => continue 'main,
                        OpResult::Failed => return result,
                    }
                }
            } else {
                match chars.shift_iterator_forward() {
                    OpResult::Success => {}
                    OpResult::Failed => {
                        return result;
                    }
                }
            }
        }

        panic!("should be unreachable");
    }

    /// pattern `(__)*2`
    pub fn many_on_repeat_2(search: &str) -> Vec<&str> {
        let mut result = Vec::<&str>::new();
        let mut chars = PeakableIterator::new(search);

        loop {
            // `(__)*` — a failed peek means there is not enough text for another pair.
            if let OpResult::Success = chars.peek(2) {
                loop {
                    if chars.compare_peeked(b"__") {
                        match chars.shift_peek(2) {
                            OpResult::Success => {}
                            OpResult::Failed => break,
                        }
                    } else {
                        chars.reset_peek();
                        break;
                    }
                }
            }

            match chars.shift_peek(1) {
                OpResult::Success => {}
                OpResult::Failed => return result,
            }

            if chars.compare_peeked(b"2") {
                result.push(chars.get_str_from_next_to_peek());
                chars.set_next_to_peek();
            } else {
                chars.reset_peek();
            }

            match chars.shift_iterator_forward() {
                OpResult::Success => {}
                OpResult::Failed => return result,
            }
        }
    }

    #[test]
    fn many_on_repeat_2_test() {
        let search = "1___2  1__2   1____2";
        let result = many_on_repeat_2(search);
        assert_eq!(result, vec!["__2", "__2", "____2"]);
    }

    /// pattern `(__)?2`
    pub fn many_on_repeat_3(search: &str) -> Vec<&str> {
        let mut result = Vec::<&str>::new();
        let mut chars = PeakableIterator::new(search);

        loop {
            // `(__)?` — keep one pair when it matches, otherwise test `2` at `next`.
            if let OpResult::Success = chars.peek(2) {
                if !chars.compare_peeked(b"__") {
                    chars.reset_peek();
                }
            }

            match chars.shift_peek(1) {
                OpResult::Success => {}
                OpResult::Failed => return result,
            }

            if chars.compare_peeked(b"2") {
                result.push(chars.get_str_from_next_to_peek());
                chars.set_next_to_peek();
                continue;
            }

            match chars.shift_iterator_forward() {
                OpResult::Success => {}
                OpResult::Failed => return result,
            }
            chars.reset_peek();
        }
    }

    #[test]
    fn many_on_repeat_3_test() {
        let search = "2  1__2   1____2";
        let result = many_on_repeat_3(search);
        assert_eq!(result, vec!["2", "__2", "__2"]);
    }

    /// pattern `(__){2,3}2`
    pub fn many_on_repeat_4(search: &str) -> Vec<&str> {
        let mut result = Vec::<&str>::new();
        let mut chars = PeakableIterator::new(search);

        loop {
            // Take two `__` pairs, and a third when it is present.
            let mut pairs = 0usize;
            if let OpResult::Success = chars.peek(2) {
                loop {
                    if !chars.compare_peeked(b"__") {
                        chars.reset_peek();
                        break;
                    }
                    pairs += 1;
                    if pairs == 3 {
                        break;
                    }
                    match chars.shift_peek(2) {
                        OpResult::Success => {}
                        OpResult::Failed => break,
                    }
                }
            }

            if pairs >= 2 {
                let took_third = pairs == 3;
                match chars.shift_peek(1) {
                    OpResult::Success => {}
                    OpResult::Failed => return result,
                }
                if chars.compare_peeked(b"2") {
                    result.push(chars.get_str_from_next_to_peek());
                    chars.set_next_to_peek();
                    continue;
                }
                if took_third {
                    // The third pair ate the byte where `2` has to sit. Try exactly two pairs.
                    match chars.reset_and_start_new_peek(2) {
                        OpResult::Success => {}
                        OpResult::Failed => return result,
                    }
                    if chars.compare_peeked(b"__") {
                        match chars.shift_peek(2) {
                            OpResult::Success if chars.compare_peeked(b"__") => {
                                match chars.shift_peek(1) {
                                    OpResult::Success => {}
                                    OpResult::Failed => return result,
                                }
                                if chars.compare_peeked(b"2") {
                                    result.push(chars.get_str_from_next_to_peek());
                                    chars.set_next_to_peek();
                                    continue;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }

            match chars.reset_and_start_new_peek(1) {
                OpResult::Success => {}
                OpResult::Failed => return result,
            }
            match chars.shift_iterator_forward() {
                OpResult::Success => {}
                OpResult::Failed => return result,
            }
            chars.reset_peek();
        }
    }

    #[test]
    fn many_on_repeat_4_test() {
        let search = "1__2  1____2   1______2  1________2";
        let result = many_on_repeat_4(search);
        assert_eq!(result, vec!["____2", "______2", "______2"]);
    }
}
