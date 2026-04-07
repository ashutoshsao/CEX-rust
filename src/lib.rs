pub mod ordering_and_pricing {
    pub mod order_intake_pipeline;
}

pub use ordering_and_pricing::order_intake_pipeline::process_incoming_order;