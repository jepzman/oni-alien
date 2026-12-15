use std::ffi::c_char;

extern "C" {
    fn strlen(text: *const c_char) -> usize;
}

fn main() {
    let length = unsafe { strlen(c"tablea".as_ptr()) };
    println!("{length}");
}
