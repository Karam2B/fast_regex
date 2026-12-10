//! This is a different approach to the problem that uses
//! another pointer to represent a portion of the string
//! that has been "peeked"

use core::fmt;
use std::{cmp, marker::PhantomData, ptr::NonNull};

/// Iterator by bytes over string with the ability to peek ahead and match start
///
/// This should conceptually work similar to `(iterator: std::slice::Iter<u8>, peaked_values: Vec<char>)`
/// but designed to be more efficient.
pub struct PeakableIterator<'haystack> {
    /// The pointer to the next element, or the past-the-end location
    /// if the iterator is empty
    pub(crate) next: NonNull<u8>,

    /// How much next has been shifted forward
    ///
    /// optimization opportunity: always 0 when looking for one match
    /// would the compiler dismiss this field?
    pub(crate) next_shift: usize,

    /// The non-null pointer to the past-the-end element.
    pub(crate) past_the_end: *const u8,

    /// The pointer to the peeked element
    // peek_shift: usize,
    pub(crate) peek_len: usize,

    /// shift to the peeked element
    ///
    /// optimization opportunity: always 0 when matching one pattern
    /// would the compiler dismiss this field?
    pub(crate) peek_shift: usize,

    /// Act as a reference `&'a [u8]`
    pub(crate) _marker: PhantomData<&'haystack u8>,
}

#[must_use]
pub enum OpResult {
    Success,
    Failed,
}

#[derive(Eq)]
pub struct PinnedRange<'haystack> {
    pub range: std::ops::Range<usize>,
    // keep string from being mutated or moved while holding the range
    pub pinned: PhantomData<&'haystack u8>,
}

impl From<std::ops::Range<usize>> for PinnedRange<'_> {
    fn from(range: std::ops::Range<usize>) -> Self {
        Self {
            range,
            pinned: PhantomData,
        }
    }
}

impl cmp::PartialEq for PinnedRange<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.range == other.range
    }
}

impl fmt::Debug for PinnedRange<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PinnedRange").field(&self.range).finish()
    }
}

impl<'haystack> PeakableIterator<'haystack> {
    pub fn new(str: &'haystack str) -> Self {
        let search_byte = str.as_bytes();
        let len = search_byte.len();
        let next = NonNull::from_ref(search_byte).cast::<u8>();
        let past_the_end = unsafe { next.as_ptr().add(len) };
        Self {
            next,
            past_the_end,
            peek_len: 0,
            peek_shift: 0,
            next_shift: 0,
            _marker: PhantomData,
        }
    }

    pub fn get_str_from_point_to_peek(&self, point: usize) -> &'haystack str {
        let slice: &[u8] = unsafe {
            std::slice::from_raw_parts(
                self.next.as_ptr().add(point),
                self.peek_len + self.peek_shift - point,
            )
        };

        let str = unsafe { std::str::from_utf8_unchecked(slice) };

        str
    }

    pub fn view_first_peeked_byte(&self) -> &'haystack u8 {
        if self.peek_len != 1 {
            panic!("peek length is not 1: {:?}", self.peek_len);
        }
        unsafe { &*self.next.as_ptr().add(self.peek_shift) }
    }

    pub fn peek(&mut self, len: usize) -> OpResult {
        if self.next.as_ptr() as usize + len > self.past_the_end as usize {
            return OpResult::Failed;
        }

        self.peek_len += len;
        OpResult::Success
    }

    // reset past peek operation, this keeps the shift
    pub fn reset_peek(&mut self) {
        self.peek_len = 0;
    }

    pub fn reset_shift_peek(&mut self) {
        self.peek_shift = 0;
    }

    pub fn shift_peek(&mut self, shift: usize) -> OpResult {
        if self.next.as_ptr() as usize + self.peek_shift + self.peek_len + shift
            > self.past_the_end as usize
        {
            return OpResult::Failed;
        }

        self.next_shift += self.peek_shift;
        self.peek_shift += self.peek_len;
        self.peek_len = shift;
        OpResult::Success
    }

    /// reset old `peek` operation and start new
    pub fn reset_and_start_new_peek(&mut self, len: usize) -> OpResult {
        self.peek_shift = 0;
        self.peek_len = 0;
        self.peek(len)
    }

    pub fn shift_iterator_forward(&mut self) -> OpResult {
        if self.next.as_ptr() as usize + 1 + self.peek_shift + self.peek_len
            > self.past_the_end as usize
        {
            return OpResult::Failed;
        }

        self.next = unsafe { self.next.add(1) };
        self.next_shift += 1;
        OpResult::Success
    }

    pub fn get_range_from_next_to_peek(&self) -> PinnedRange<'haystack> {
        let start = self.next_shift;
        PinnedRange {
            range: start..start + self.peek_len + self.peek_shift,
            pinned: PhantomData,
        }
    }

    pub fn get_str_from_next_to_peek(&self) -> &'haystack str {
        let range = 0usize..self.peek_len + self.peek_shift;

        let slice: &[u8] = unsafe {
            std::slice::from_raw_parts(self.next.as_ptr(), self.peek_len + self.peek_shift)
        };

        let str = unsafe { std::str::from_utf8_unchecked(slice) };

        str
    }

    pub fn set_next_to_peek(&mut self) {
        let next_shift = self.peek_shift + self.peek_len;
        self.next_shift += next_shift;
        self.next = unsafe { self.next.add(next_shift) };
        self.peek_len = 0;
        self.peek_shift = 0;
    }
    pub fn compare_peeked(&self, pattern_bytes: &[u8]) -> bool {
        if pattern_bytes.len() != self.peek_len {
            panic!("pattern bytes length does not match peek length");
        }
        let mut count = 1usize;
        for byte in pattern_bytes.into_iter().rev() {
            // compare last first
            if unsafe {
                // attempt to subtract with overflow: patter len is always greater that peek_len, so this will never happen
                *self
                    .next
                    .as_ptr()
                    .add(self.peek_shift + self.peek_len - count)
            } != *byte
            {
                return false;
            }
            count += 1;
        }

        true
    }
}
