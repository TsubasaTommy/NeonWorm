use ringbuf::{
    traits::Split,
    HeapRb,
};

pub type RingBufferProducer = ringbuf::HeapProd<f32>;
pub type RingBufferConsumer = ringbuf::HeapCons<f32>;

pub fn create_ring_buffer(capacity: usize) -> (RingBufferProducer, RingBufferConsumer) {
    HeapRb::<f32>::new(capacity).split()
}
