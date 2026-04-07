use cex_rust::process_incoming_order;

fn main() {
    let processing = process_incoming_order("LIMIT", "BUY", 110, 10, 100, 105);
    println!("Processing: {}", processing);
}