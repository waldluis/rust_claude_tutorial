// Keep this the only test in the file: the counter is global.
use step09_unsafe_ffi::*;

#[test]
fn frees_every_ring() {
    let a = RingBuffer::new(4).unwrap();
    {
        let _b = RingBuffer::new(4).unwrap();
        assert_eq!(live_rings(), 2);
    }
    assert_eq!(live_rings(), 1);
    drop(a);
    assert_eq!(live_rings(), 0);
}
