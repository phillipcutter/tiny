pub struct Allocator {
    register_count: usize,
}

impl Allocator {
    pub fn new(register_count: usize) -> Self {
        Allocator { register_count }
    }
}
