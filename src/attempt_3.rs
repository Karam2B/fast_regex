//! good try but was immature, I think I should figure out the
//! best way the trait system should handle matching first.
//!
//!

pub struct MatchMany<Pattern>(pub Pattern);

pub struct MatchOne<Pattern>(pub Pattern);

pub struct LiteralPattern<'pattern>(pub &'pattern [u8], pub usize);

/// It has two use cases:
///     1. As a pattern to represent `pattern` or `(pattern){1}`
///     2. Control identifier used by `ManyMatch` and `MatchOne` to decide how the first pattern should be matched
///
pub struct OneRepitition<T>(pub T);

pub struct NoCapture<T>(pub T);

pub struct Capture<T>(pub T);

pub struct ZeroOrMoreRepitition<T>(pub T);

pub struct ConstBoundRepitition<T, const MIN: usize, const MAX: usize>(pub T);

impl<'haystack, T, R> MatchMany<(OneRepitition<T>, R)>
where
    T: Pattern<'haystack>,
    R: Pattern<'haystack>,
{
    fn search(
        self,
        search: &'haystack str,
    ) -> Vec<Match<PinnedRange<'haystack>, (T::Capture, R::Capture)>> {
        let mut chars = Chars::new(search);
        let mut matches = Vec::<Match<PinnedRange<'haystack>, (T::Capture, R::Capture)>>::new();

        // `init_capture` is the frontier before this peek. After `pattern_peek`
        // that same call points at the end, so the captured slice is empty.
        let mut capture_point = self.0.0.0.init_capture(&chars);
        let mut r_capture_point = self.0.1.init_capture(&chars);
        match self.0.0.0.pattern_peek(&mut chars) {
            OpResult::Success => {}
            OpResult::Failed => {
                return matches;
            }
        }

        loop {
            if self.0.0.0.pattern_compare(&mut chars) {
                let inner_matches = Some(());

                if let Some(_) = inner_matches {
                    let capture = self.0.0.0.pattern_capture(&mut chars, capture_point);
                    matches.push(Match {
                        entire_match: chars.get_range_from_next_to_peek(),
                        captures: (
                            capture,
                            self.0.1.pattern_capture(&mut chars, r_capture_point),
                        ),
                    });

                    chars.set_next_to_peek();
                    capture_point = self.0.0.0.init_capture(&chars);
                    r_capture_point = self.0.1.init_capture(&chars);

                    match self.0.0.0.pattern_peek(&mut chars) {
                        OpResult::Success => {}
                        OpResult::Failed => {
                            return matches;
                        }
                    }
                } else {
                    match self.0.0.0.pattern_reset_and_start_new_peek(&mut chars) {
                        OpResult::Success => {}
                        OpResult::Failed => {
                            return matches;
                        }
                    }
                    match chars.shift_iterator_forward() {
                        OpResult::Success => {}
                        OpResult::Failed => {
                            return matches;
                        }
                    }
                }
            } else {
                match chars.shift_iterator_forward() {
                    OpResult::Success => {}
                    OpResult::Failed => {
                        return matches;
                    }
                }
            }
        }
    }
}

impl<'haystack, T> MatchMany<(ZeroOrMoreRepitition<T>, ())>
where
    T: Pattern<'haystack>,
{
    fn search(self, search: &'haystack str) -> Vec<Match<PinnedRange<'haystack>, (T::Capture,)>> {
        let mut chars = Chars::new(search);
        let mut matches = Vec::<Match<PinnedRange<'haystack>, (T::Capture,)>>::new();

        loop {
            let capture_point = self.0.0.0.init_capture(&chars);
            if let OpResult::Success = self.0.0.0.pattern_peek(&mut chars) {
                loop {
                    if self.0.0.0.pattern_compare(&mut chars) {
                        match self.0.0.0.pattern_shift_peek(&mut chars) {
                            OpResult::Success => {}
                            OpResult::Failed => break,
                        }
                    } else {
                        chars.reset_peek();
                        break;
                    }
                }
            }

            let inner_matches = Some(());

            if let Some(_) = inner_matches {
                matches.push(Match {
                    entire_match: chars.get_range_from_next_to_peek(),
                    captures: (self.0.0.0.pattern_capture(&mut chars, capture_point),),
                });
                chars.set_next_to_peek();
                match chars.shift_iterator_forward() {
                    OpResult::Success => {}
                    OpResult::Failed => return matches,
                }
            } else {
                match chars.shift_iterator_forward() {
                    OpResult::Success => chars.reset_peek(),
                    OpResult::Failed => return matches,
                }
            };
        }
    }
}

pub trait Pattern<'haystack> {
    const WILL_CAPTURE: bool;
    type Capture;
    type CapturePoint;
    fn init_capture(&self, chars: &Chars<'haystack>) -> Self::CapturePoint;
    fn pattern_peek(&self, chars: &mut Chars) -> OpResult;
    fn pattern_match(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Option<Match<PinnedRange<'haystack>, Self::Capture>>;

    fn pattern_capture(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Self::Capture;

    fn pattern_match_no_capture(
        &self,
        chars: &mut Chars<'haystack>,
    ) -> Option<Match<PinnedRange<'haystack>, ()>>;
    fn pattern_compare(&self, chars: &mut Chars) -> bool;
    fn pattern_shift_peek(&self, chars: &mut Chars) -> OpResult;
    fn pattern_reset_and_start_new_peek(&self, chars: &mut Chars) -> OpResult {
        chars.reset_peek();
        chars.reset_shift_peek();
        self.pattern_peek(chars)
    }
}

impl<'haystack, T> Pattern<'haystack> for ZeroOrMoreRepitition<T>
where
    T: Pattern<'haystack>,
{
    const WILL_CAPTURE: bool = T::WILL_CAPTURE;

    type Capture = T::Capture;

    type CapturePoint = T::CapturePoint;

    fn init_capture(&self, chars: &Chars<'haystack>) -> Self::CapturePoint {
        todo!()
    }

    fn pattern_peek(&self, chars: &mut Chars) -> OpResult {
        todo!()
    }

    fn pattern_match(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Option<Match<PinnedRange<'haystack>, Self::Capture>> {
        todo!()
    }

    fn pattern_capture(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Self::Capture {
        todo!()
    }

    fn pattern_match_no_capture(
        &self,
        chars: &mut Chars<'haystack>,
    ) -> Option<Match<PinnedRange<'haystack>, ()>> {
        todo!()
    }

    fn pattern_compare(&self, chars: &mut Chars) -> bool {
        todo!()
    }

    fn pattern_shift_peek(&self, chars: &mut Chars) -> OpResult {
        todo!()
    }
}

impl<'haystack, T> Pattern<'haystack> for OneRepitition<T>
where
    T: Pattern<'haystack>,
{
    const WILL_CAPTURE: bool = T::WILL_CAPTURE;

    type Capture = T::Capture;

    type CapturePoint = T::CapturePoint;

    fn init_capture(&self, chars: &Chars<'haystack>) -> Self::CapturePoint {
        todo!()
    }

    fn pattern_peek(&self, chars: &mut Chars) -> OpResult {
        todo!()
    }

    fn pattern_match(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Option<Match<PinnedRange<'haystack>, Self::Capture>> {
        todo!()
    }

    fn pattern_capture(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Self::Capture {
        todo!()
    }

    fn pattern_match_no_capture(
        &self,
        chars: &mut Chars<'haystack>,
    ) -> Option<Match<PinnedRange<'haystack>, ()>> {
        todo!()
    }

    fn pattern_compare(&self, chars: &mut Chars) -> bool {
        todo!()
    }

    fn pattern_shift_peek(&self, chars: &mut Chars) -> OpResult {
        todo!()
    }
}

impl<'haystack, 'pattern> Pattern<'haystack> for LiteralPattern<'pattern> {
    const WILL_CAPTURE: bool = true;
    type Capture = &'haystack str;
    type CapturePoint = usize;
    fn init_capture(&self, chars: &Chars<'_>) -> Self::CapturePoint {
        chars.peek_shift + chars.peek_len
    }

    fn pattern_peek(&self, chars: &mut Chars) -> OpResult {
        chars.peek(self.1)
    }

    fn pattern_capture(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Self::Capture {
        chars.get_str_from_point_to_peek(init_capture)
    }

    fn pattern_reset_and_start_new_peek(&self, chars: &mut Chars) -> OpResult {
        chars.reset_and_start_new_peek(self.1)
    }

    fn pattern_match(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Option<Match<PinnedRange<'haystack>, Self::Capture>> {
        if chars.compare_peeked(self.0) {
            Some(Match {
                entire_match: chars.get_range_from_next_to_peek(),
                captures: chars.get_str_from_point_to_peek(init_capture),
            })
        } else {
            None
        }
    }

    fn pattern_match_no_capture(
        &self,
        chars: &mut Chars<'haystack>,
    ) -> Option<Match<PinnedRange<'haystack>, ()>> {
        if chars.compare_peeked(self.0) {
            Some(Match {
                entire_match: chars.get_range_from_next_to_peek(),
                captures: (),
            })
        } else {
            None
        }
    }

    fn pattern_compare(&self, chars: &mut Chars) -> bool {
        chars.compare_peeked(self.0)
    }

    fn pattern_shift_peek(&self, chars: &mut Chars) -> OpResult {
        chars.shift_peek(self.0.len())
    }
}

impl<'a, T> Pattern<'a> for NoCapture<T>
where
    T: Pattern<'a>,
{
    const WILL_CAPTURE: bool = false;
    type Capture = ();
    type CapturePoint = ();

    fn init_capture(&self, chars: &Chars<'a>) -> Self::CapturePoint {}

    fn pattern_peek(&self, chars: &mut Chars) -> OpResult {
        self.0.pattern_peek(chars)
    }

    fn pattern_capture(&self, _: &mut Chars<'a>, _: Self::CapturePoint) -> Self::Capture {}

    fn pattern_match(
        &self,
        chars: &mut Chars<'a>,
        _: Self::CapturePoint,
    ) -> Option<Match<PinnedRange<'a>, Self::Capture>> {
        self.0.pattern_match_no_capture(chars)
    }

    fn pattern_compare(&self, chars: &mut Chars) -> bool {
        self.0.pattern_compare(chars)
    }

    fn pattern_match_no_capture(
        &self,
        chars: &mut Chars<'a>,
    ) -> Option<Match<PinnedRange<'a>, ()>> {
        self.0.pattern_match_no_capture(chars)
    }

    fn pattern_shift_peek(&self, chars: &mut Chars) -> OpResult {
        self.0.pattern_shift_peek(chars)
    }

    fn pattern_reset_and_start_new_peek(&self, chars: &mut Chars) -> OpResult {
        self.0.pattern_reset_and_start_new_peek(chars)
    }
}

impl<'haystack> Pattern<'haystack> for () {
    const WILL_CAPTURE: bool = false;

    type Capture = ();

    type CapturePoint = ();

    fn init_capture(&self, _: &Chars<'haystack>) -> Self::CapturePoint {}

    fn pattern_peek(&self, _: &mut Chars) -> OpResult {
        OpResult::Success
    }

    fn pattern_match(
        &self,
        _: &mut Chars<'haystack>,
        _: Self::CapturePoint,
    ) -> Option<Match<PinnedRange<'haystack>, Self::Capture>> {
        None
    }

    fn pattern_capture(&self, _: &mut Chars<'haystack>, _: Self::CapturePoint) -> Self::Capture {}

    fn pattern_match_no_capture(
        &self,
        _: &mut Chars<'haystack>,
    ) -> Option<Match<PinnedRange<'haystack>, ()>> {
        None
    }

    fn pattern_compare(&self, _: &mut Chars) -> bool {
        true
    }

    fn pattern_shift_peek(&self, _: &mut Chars) -> OpResult {
        OpResult::Success
    }

    fn pattern_reset_and_start_new_peek(&self, _: &mut Chars) -> OpResult {
        OpResult::Success
    }
}

impl<'haystack, P0, P1> Pattern<'haystack> for (P0, P1)
where
    P0: Pattern<'haystack>,
    P1: Pattern<'haystack>,
{
    const WILL_CAPTURE: bool = P0::WILL_CAPTURE || P1::WILL_CAPTURE;

    type Capture = (P0::Capture, P1::Capture);

    type CapturePoint = (P0::CapturePoint, P1::CapturePoint);

    fn init_capture(&self, chars: &Chars<'haystack>) -> Self::CapturePoint {
        // (self.0.init_capture(chars), self.1.init_capture(chars))
        todo!()
    }

    fn pattern_peek(&self, chars: &mut Chars) -> OpResult {
        todo!()
        // if let OpResult::Failed = self.0.pattern_peek(chars) {
        //     return OpResult::Failed;
        // };
        // self.1.pattern_peek(chars)
    }

    fn pattern_match(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Option<Match<PinnedRange<'haystack>, Self::Capture>> {
        todo!()
    }

    fn pattern_capture(
        &self,
        chars: &mut Chars<'haystack>,
        init_capture: Self::CapturePoint,
    ) -> Self::Capture {
        todo!()
    }

    fn pattern_match_no_capture(
        &self,
        chars: &mut Chars<'haystack>,
    ) -> Option<Match<PinnedRange<'haystack>, ()>> {
        todo!()
    }

    fn pattern_compare(&self, chars: &mut Chars) -> bool {
        todo!()
    }

    fn pattern_shift_peek(&self, chars: &mut Chars) -> OpResult {
        todo!()
    }
}

#[derive(Debug, PartialEq)]
pub struct Match<M, C> {
    pub entire_match: M,
    pub captures: C,
}

#[test]
fn literal_pattern_test() {
    let op = MatchMany(
        //
        (OneRepitition(LiteralPattern(b"el", 2)), ()),
    );
    let result = op.search("hello woeld");
    assert_eq!(
        result,
        vec![
            Match {
                entire_match: (1..3).into(),
                captures: ("el", ())
            },
            Match {
                entire_match: (8..10).into(),
                captures: ("el", ())
            },
        ]
    );

    let op = MatchMany(
        //
        (ZeroOrMoreRepitition(LiteralPattern(b"__", 2)), ()),
    );
    let result = op.search("1__2  1___2");
    assert_eq!(
        result,
        vec![
            Match {
                entire_match: (0..0).into(),
                captures: ("",)
            },
            Match {
                entire_match: (1..3).into(),
                captures: ("__",)
            },
            Match {
                entire_match: (4..4).into(),
                captures: ("",)
            },
            Match {
                entire_match: (5..5).into(),
                captures: ("",)
            },
            Match {
                entire_match: (6..6).into(),
                captures: ("",)
            },
            Match {
                entire_match: (7..9).into(),
                captures: ("__",)
            },
            Match {
                entire_match: (10..10).into(),
                captures: ("",)
            },
            Match {
                entire_match: (11..11).into(),
                captures: ("",)
            },
        ]
    );

    /// `(1)(__){0,}(2)`
    /// Input: `1___2 1__2`
    /// Match {
    ///     entire_match: 6..10,
    ///     captures: ("1", vec!("__"), "2")
    /// }
    ///
    ///
    let op = MatchMany(
        //
        (
            OneRepitition(LiteralPattern(b"1", 1)),
            (
                ZeroOrMoreRepitition(LiteralPattern(b"__", 2)),
                OneRepitition(LiteralPattern(b"2", 3)),
            ),
        ),
    );
    let result = op.search("1__2  1___2");
    assert_eq!(
        result,
        vec![Match {
            entire_match: (0..3).into(),
            captures: ("1", ("__", "2"))
        },]
    )
}
