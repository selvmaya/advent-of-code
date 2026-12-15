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
    pub fn get_row(&self, row: usize) -> Option<&[T]> {
        let i = self.width * row;
        self.vec.get(i..(i + self.width))
    }
    pub fn get_row_mut(&mut self, row: usize) -> Option<&mut [T]> {
        let i = self.width * row;
        self.vec.get_mut(i..(i + self.width))
    }
    pub fn get_coord(&self, row: usize, column: usize) -> Option<&T> {
        let i = self.width * row;
        self.vec.get(i + column)
    }
    pub fn get_coord_mut(&mut self, row: usize, column: usize) -> Option<&mut T> {
        let i = self.width * row;
        self.vec.get_mut(i + column)
    }
}
