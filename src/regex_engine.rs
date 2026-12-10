use std::{hash::Hash, ops::Range};

use crate::peakable_iterator::PeakableIterator;

pub struct RegexEngine<'pattern> {
    patterns: Vec<Count<'pattern>>,
}

pub struct Count<'pattern> {
    min: usize,
    max: Max,
    bytes: &'pattern [u8],
}

pub enum Max {
    Cieled(usize),
    Infinate,
}

pub enum Pattern<'pattern> {
    Literal(&'pattern [u8]),
    AnyOf(Vec<Pattern<'pattern>>),
    Dot,
}

impl<'p> RegexEngine<'p> {
    pub fn compile_regex(pattern: &'p str) -> Result<Self, &'static str> {
        let mut patterns = vec![];

        let mut chars = pattern.chars().peekable();

        while let Some(next) = chars.peek() {
            match next {
                // the special pattern indentifier
                '\\' => {}
                // group
                '(' => {
                    todo!("support group")
                }
                // open
                '[' => {
                    todo!("support any of operation")
                }
                // the any pattern
                '.' => {
                    todo!("support dot operation")
                }
                // count specifier
                '{' => {
                    todo!("support count operation")
                }

                _ => {}
            }
        }

        if pattern.len() == 0 {
            return Err("pattern is empty");
        }

        Ok(Self { patterns })
    }
    pub fn search_many(&self, haystack: &str) -> Vec<Range<usize>> {
        let mut itr = PeakableIterator::new(haystack);
        let mut results = vec![];

        results
    }
}

#[cfg(test)]
mod tests {
    use crate::regex_engine::RegexEngine;

    #[test]

    fn work_on_many_patterns() {
        RegexEngine::compile_regex("").unwrap();
        RegexEngine::compile_regex("").unwrap();
        RegexEngine::compile_regex("").unwrap();
        RegexEngine::compile_regex("").unwrap();
        RegexEngine::compile_regex("").unwrap();
    }

    #[test]
    fn test() {
        let pattern = RegexEngine::compile_regex("el").unwrap();

        let haystack = "hello woeld";

        let result = pattern.search_many(haystack);

        assert_eq!(result, vec![1..3, 8..11])
    }
}
