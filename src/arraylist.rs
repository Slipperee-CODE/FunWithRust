const INIT_SIZE: usize = 16;
const RESIZE_FACTOR: u32 = 2;

struct ArrayList {
    arr: [i32; INIT_SIZE],
    size: usize,
}

impl ArrayList {
    pub fn new() -> ArrayList{
        ArrayList {
            arr: [0; INIT_SIZE],
            size: 0,
        }
    }

    pub fn addLast(&mut self, item: i32) {
        if self.size == self.arr.len() {
            resize(self);
        }

        self.arr[self.size] = item;
        self.size += 1
    }

    pub fn removeLast() {

    }

    fn resize(arr: &mut Self, new_size: usize) {
        new_arr: [i32; new_size] = [0; new_size];
    }
}
