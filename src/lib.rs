use std::alloc::{Layout, alloc, dealloc, realloc};
use std::ops::Index;
use std::ptr::{NonNull, drop_in_place, slice_from_raw_parts_mut};

pub struct Vector<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
}

impl<T> Vector<T> {
    pub fn new() -> Self {
        Self {
            ptr: NonNull::dangling(),
            len: 0,
            cap: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn cap(&self) -> usize {
        self.cap
    }

    pub fn push(&mut self, item: T) {
        // have to be dealt with differently
        if size_of::<T>() == 0 {
            panic!("no zero sized types allowed");
        }
        if self.cap == 0 {
            let layout = Layout::array::<T>(4).expect("could not create memory layout");
            let ptr = unsafe { alloc(layout) };
            let ptr = NonNull::new(ptr as *mut T).expect("could not create NonNull pointer");
            unsafe { ptr.as_ptr().write(item) };
            self.ptr = ptr;
            self.len = 1;
            self.cap = 4;
        } else if self.len < self.cap {
            let offset = self
                .len
                .checked_mul(size_of::<T>())
                .expect("offset exceeds maximum memory");
            assert!(offset < isize::MAX as usize);
            unsafe { self.ptr.as_ptr().add(self.len).write(item) };
            self.len += 1;
        } else {
            let new_cap = self.cap.checked_mul(2).expect("could not allocate memory");
            let layout = Layout::array::<T>(self.cap).expect("could not create memory layout");
            let ptr = unsafe {
                let ptr = realloc(self.ptr.as_ptr() as *mut u8, layout, new_cap);
                let ptr = NonNull::new(ptr as *mut T).expect("could not allocate memory");
                self.ptr.as_ptr().add(self.len).write(item);
                ptr
            };
            self.ptr = ptr;
            self.len += 1;
            self.cap = new_cap;
        }
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        Some(unsafe { &*self.ptr.as_ptr().add(index) })
    }
}

impl<T> Drop for Vector<T> {
    fn drop(&mut self) {
        let size = size_of::<T>() * self.cap;
        let align = align_of::<T>();
        let layout = Layout::from_size_align(size, align).expect("could not create memory layout");
        unsafe {
            drop_in_place(slice_from_raw_parts_mut(self.ptr.as_ptr(), self.len));
            dealloc(self.ptr.as_ptr() as *mut u8, layout);
        }
    }
}

impl<T> Index<usize> for Vector<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        if index >= self.len {
            panic!("index out of bounds")
        }
        unsafe { &*self.ptr.as_ptr().add(index) }
    }
}

#[cfg(test)]
mod tests {
    use crate::Vector;

    #[test]
    fn vector_push() {
        let mut v: Vector<u8> = Vector::new();
        v.push(1);
        v.push(2);
        v.push(3);
        assert_eq!(v.len(), 3);
        assert_eq!(v.cap(), 4);
    }

    #[test]
    fn vector_push_realloc() {
        let mut v: Vector<u8> = Vector::new();
        v.push(1);
        v.push(2);
        v.push(3);
        v.push(4);
        v.push(5);
        assert_eq!(v.len(), 5);
        assert_eq!(v.cap(), 8);
    }

    #[test]
    fn vector_get() {
        let mut v: Vector<u8> = Vector::new();
        v.push(1);
        v.push(2);
        v.push(3);
        assert_eq!(v.get(1), Some(&2));
        assert_eq!(v.get(3), None);
    }

    #[test]
    fn vector_index() {
        let mut v: Vector<u8> = Vector::new();
        v.push(6);
        v.push(9);
        v.push(12);
        assert_eq!(v[1], 9);
        assert_eq!(v[2], 12);
        assert_eq!(v.get(3), None);
    }
}
