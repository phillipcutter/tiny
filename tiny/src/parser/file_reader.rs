use std::fs;

pub struct FileReader {
    // path: String,
    contents: String,
    idx: usize,
}

impl FileReader {
    pub fn new(path: String) -> Self {
        let contents = fs::read_to_string(path.to_owned())
            .unwrap_or_else(|_| panic!("Could not open file {}", path));
        FileReader {
            // path,
            contents,
            idx: 0,
        }
    }

    pub fn new_from_string(contents: String) -> Self {
        FileReader {
            // path,
            contents,
            idx: 0,
        }
    }

    pub fn get_line_position(&self) -> usize {
        // self.idx relative to the start of the current line
        self.contents[..self.idx]
            .chars()
            .rev()
            .take_while(|&c| c != '\n')
            .count()
    }

    pub fn next_char(&mut self) -> char {
        // Do we want to return a special EOF type here at some point? (rather than null byte)
        let c = self.contents.chars().nth(self.idx).unwrap_or('\0');
        self.idx += 1;
        c
    }

    pub fn rewind_n(&mut self, n: i32) {
        for _ in 0..n {
            self.rewind_once();
        }
    }

    pub fn rewind_once(&mut self) {
        if self.idx <= 0 {
            panic!("Cannot rewind pass file reader index {}", self.idx);
        }
        self.idx -= 1
    }

    pub fn is_eof(&self) -> bool {
        self.idx >= self.contents.len()
    }

    pub fn line_number(&self) -> usize {
        self.contents
            .chars()
            .take(self.idx)
            .filter(|&c| c == '\n')
            .count()
            + 1
    }

    pub fn lines_with_line_numbers(&self, start: usize, end: usize) -> Vec<(usize, String)> {
        let mut lines = Vec::new();
        let mut line_number = 1;
        let mut line_start = 0;
        for (i, c) in self.contents.chars().enumerate() {
            if c == '\n' {
                if line_number >= start && line_number <= end {
                    lines.push((line_number, self.contents[line_start..i].to_string()));
                }
                line_number += 1;
                line_start = i + 1;
            }
        }
        lines
    }

    pub fn current_line(&self) -> String {
        let mut start = self.idx;
        let mut end = self.idx;
        while start > 0 && self.contents.chars().nth(start - 1) != Some('\n') {
            start -= 1;
        }
        while end < self.contents.len() && self.contents.chars().nth(end) != Some('\n') {
            end += 1;
        }
        self.contents[start..end].to_string()
    }
}
