use crate::page;

page!(
    pub align(32) struct BookTop {
        bid_price: u64,
        bid_qty: u64,
        ask_price: u64,
        ask_qty: u64,
    }
);

#[inline(always)]
pub fn order_flow_imbalance(prev: &BookTop, curr: &BookTop) -> i64 {
    let e_bid = if curr.bid_price > prev.bid_price {
        curr.bid_qty as i64
    } else if curr.bid_price < prev.bid_price {
        -(prev.bid_qty as i64)
    } else {
        (curr.bid_qty as i64) - (prev.bid_qty as i64)
    };

    let e_ask = if curr.ask_price < prev.ask_price {
        curr.ask_qty as i64
    } else if curr.ask_price > prev.ask_price {
        -(prev.ask_qty as i64)
    } else {
        (curr.ask_qty as i64) - (prev.ask_qty as i64)
    };

    e_bid - e_ask
}
