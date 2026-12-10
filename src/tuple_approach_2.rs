//! represent the way I see trait system to handle "infinate tuples"

pub struct NullPattern;
pub struct BasicPattern;
pub struct Nest<T>(pub T);

pub struct Capture<T>(pub T);
pub struct NoCapture<T>(pub T);
pub struct ContiniousCapture<T>(pub T);
pub struct ZeroOrMoreRep<T>(pub T);
pub struct OneRep<T>(pub T);

pub trait Pattern {
    type MayCapture;
    type Capture;
    fn find_p(&self) -> Self::Capture {
        panic!()
    }
}

impl Pattern for BasicPattern {
    type MayCapture = String;
    type Capture = ();
}

impl Pattern for NullPattern {
    type MayCapture = ();
    type Capture = ();
}

// sequential pattern
impl<T0, T> Pattern for OneRep<(T0, T)>
where
    T0: Pattern,
    T: Pattern,
{
    type MayCapture = (T0::MayCapture, T::MayCapture);
    type Capture = (T0::Capture, T::Capture);
}

impl<T0, T> Pattern for ZeroOrMoreRep<(ContiniousCapture<T0>, T)>
where
    T0: Pattern,
    T: Pattern,
{
    type MayCapture = (T0::MayCapture, T::MayCapture);
    type Capture = (T0::Capture, T::Capture);
}

impl<T0, T> Pattern for ZeroOrMoreRep<(T0, T)>
where
    T0: Pattern,
    T: Pattern,
{
    type MayCapture = (Vec<T0::MayCapture>, T::MayCapture);
    type Capture = (Vec<T0::Capture>, T::Capture);
}

impl<T> Pattern for NoCapture<T>
where
    T: Pattern,
{
    type MayCapture = T::MayCapture;

    type Capture = T::Capture;
}

impl<T> Pattern for Capture<T>
where
    T: Pattern,
{
    type MayCapture = T::MayCapture;

    type Capture = T::MayCapture;
}

pub struct MapVec<F, T>(pub F, fn(F) -> T);
impl<T, I, F> Pattern for MapVec<F, T>
where
    T: Pattern<MayCapture = Vec<I>>,
{
    type MayCapture = Vec<T>;

    type Capture = ();
}

#[cfg(test)]
mod tests {
    use std::num::FpCategory::Zero;

    use super::*;

    #[test]
    fn test_chars_new() {
        // (:?__(/d)*__)*
        let s = ZeroOrMoreRep(NoCapture((
            OneRep(NoCapture(BasicPattern)),
            ZeroOrMoreRep(Capture(BasicPattern)),
            OneRep(NoCapture(BasicPattern)),
        )));

        // __
        let s = (OneRep(NoCapture(BasicPattern)));

        // (__)

        let s = (OneRep(Capture(BasicPattern)));

        // 1    2  3   4
        // __(:?__(/d)*__)*
        let s = OneRep(NoCapture((
            BasicPattern, // 1.
            Nest(ZeroOrMoreRep(NoCapture((
                BasicPattern, // 2
                Nest(ZeroOrMoreRep(Capture((
                    BasicPattern, // 3
                    Nest(BasicPattern), // 4
                                  // Nest(OneRep(NoCapture((
                                  //     BasicPattern, // 4
                                  //     Nest(NullPattern),
                                  // )))),
                )))),
            )))),
        )));

        // 1    2  3   4   5
        // __(:?__(/d)*__)*__
        let s = OneRep((
            // 1.
            BasicPattern,
            ZeroOrMoreRep((
                // 2 3 4.
                OneRep((
                    // 2.
                    BasicPattern,
                    ZeroOrMoreRep((
                        // 3.
                        ContiniousCapture(Capture(BasicPattern)),
                        // 4.
                        BasicPattern,
                    )),
                )),
                // 5
                OneRep((BasicPattern, NullPattern)),
            )),
        ));

        let p = s.find_p();
    }
}
