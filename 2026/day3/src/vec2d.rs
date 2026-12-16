#[derive(Debug)]
pub struct Vec2d<T> {
    pub(crate) vec: Vec<T>,
    pub(crate) width: usize,
    pub(crate) height: usize,
}

impl<T> Vec2d<T> {
    pub fn new(vec: Vec<T>, width: usize) -> Self {
        let height = vec.len() / width;
        assert_eq!(width * height, vec.len(), "should be rectangular");

        Self { vec, width, height }
    }
    pub fn get_index(&self, i: usize) -> Option<&T> {
        self.vec.get(i)
    }
    pub fn get_row(&self, y: usize) -> Option<&[T]> {
        let row_i = y * self.width;
        self.vec.get(row_i..(row_i + self.width))
    }
    pub fn get_row_mut(&mut self, y: usize) -> Option<&mut [T]> {
        let row_i = y * self.width;
        self.vec.get_mut(row_i..(row_i + self.width))
    }
    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.vec.chunks(self.width)
    }
    pub fn get_from_coord(&self, x: usize, y: usize) -> Option<&T> {
        let row_i = y * self.width;
        self.vec.get(row_i + x)
    }
    pub fn get_from_coord_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        let row_i = y * self.width;
        self.vec.get_mut(row_i + x)
    }
    pub fn coord_from_index(&self, i: usize) -> (usize, usize) {
        let x = i % self.width;
        let y = i / self.height;
        (x, y)
    }
}
