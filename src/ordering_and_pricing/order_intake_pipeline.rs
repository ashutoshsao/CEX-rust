// process_incoming_order: The gateway to your exchange.
//   Every order is validated, then classified.
//
// INPUT:
//   order_type: &str → "MARKET" or "LIMIT"
//   side: &str       → "BUY" or "SELL"
//   price: u64       → limit price (0 for market orders)
//   qty: u64         → quantity to trade
//   best_bid: u64    → highest resting buy price on the book
//   best_ask: u64    → lowest resting sell price on the book
//
// OUTPUT:
//   &'static str → one of: "REJECTED", "IMMEDIATE", "RESTING"
//
// STEP 1 — Validate:
//   - order_type must be "MARKET" or "LIMIT"  → else REJECTED
//   - side must be "BUY" or "SELL"            → else REJECTED
//   - qty must be > 0                         → else REJECTED
//   - if LIMIT: price must be > 0             → else REJECTED
//
// STEP 2 — Classify:
//   - MARKET orders → always IMMEDIATE
//   - LIMIT BUY  where price >= best_ask → IMMEDIATE
//   - LIMIT SELL where price <= best_bid → IMMEDIATE
//   - otherwise → RESTING
//
// EXAMPLES:
//   ("LIMIT", "BUY", 110, 10, 100, 105) → "IMMEDIATE"  (110 >= 105)
//   ("LIMIT", "BUY", 99, 10, 100, 105)  → "RESTING"    (99 < 105)
//   ("MARKET", "SELL", 0, 5, 100, 105)  → "IMMEDIATE"   (market = always)
//   ("LIMIT", "HOLD", 100, 10, 100, 105) → "REJECTED"   (bad side)
//
pub fn process_incoming_order(
    order_type: &str,
    side: &str,
    price: u64,
    qty: u64,
    best_bid: u64,
    best_ask: u64,
) -> &'static str {
    // --- STEP 1: Validation ---
    // Check order_type is "MARKET" or "LIMIT"
    if order_type != "MARKET" && order_type != "LIMIT" {
        return "REJECTED";
    }

    // TODO: Check side is "BUY" or "SELL" — reject otherwise
    if side != "BUY" && side != "SELL" {
        return "REJECTED";
    }
    // TODO: Check qty > 0 — reject otherwise
    if qty == 0 {
        return "REJECTED";
    }
    // TODO: If LIMIT order, check price > 0 — reject otherwise
    if order_type == "LIMIT" && price == 0 {
        return "REJECTED";
    }
  
    // --- STEP 2: Classification ---
    // TODO: Market orders are always IMMEDIATE
    if order_type == "MARKET" {
      return "IMMEDIATE";
    }

    // TODO: Limit buy — IMMEDIATE if price >= best_ask
    if order_type == "LIMIT" && side == "BUY" && price >= best_ask {
      return "IMMEDIATE";
    }
    // TODO: Limit sell — IMMEDIATE if price <= best_bid
    if order_type == "LIMIT" && side == "SELL" && price <= best_bid {
      return "IMMEDIATE";
    }
    // If nothing matched above, the order rests on the book
    "RESTING"
}
