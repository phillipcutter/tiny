use std::fs;

pub struct FileReader {
    path: String,
    contents: String,
    idx: usize,
}

impl FileReader {
    pub fn new(path: String) -> Self {
        let contents = fs::read_to_string(path.to_owned())
            .unwrap_or_else(|_| panic!("Could not open file {}", path));
        FileReader {
            path,
            contents,
            idx: 0,
        }
    }

    pub fn next_char(&mut self) -> char {
        // Do we want to return a special EOF type here at some point? (rather than null byte)
        let c = self.contents.chars().nth(self.idx).unwrap_or('\0');
        self.idx += 1;
        c
    }

    pub fn rewind_n(&mut self, n: i32) {
        for i in 0..n {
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
}
