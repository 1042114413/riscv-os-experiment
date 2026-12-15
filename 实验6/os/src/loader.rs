use crate::config::MAX_APP_NUM;

extern "C" {
    fn _num_app();
}

fn app_metadata() -> *const usize {
    _num_app as *const () as *const usize
}

pub fn get_num_app() -> usize {
    let count = unsafe { app_metadata().read() };
    assert!((1..=MAX_APP_NUM).contains(&count));
    count
}

pub fn get_app_data(id: usize) -> &'static [u8] {
    assert!(id < get_num_app());
    unsafe {
        let bounds = app_metadata().add(1 + 2 * id);
        let start = bounds.read();
        let end = bounds.add(1).read();
        core::slice::from_raw_parts(start as *const u8, end - start)
    }
}
