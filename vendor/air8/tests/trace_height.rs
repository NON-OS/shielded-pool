// NONOS Operating System (AGPL-3.0-or-later)

//! The trace height counts the random-row margin of the set: the schedule,
//! its last real row and 2q + margin random rows fit, or the trace doubles.
//! A schedule row past the last real row would be exempt from every
//! transition, so the height may never assume a smaller margin than the set.

use air8::shield::layout::{log_rows_for, BLOCK, BLOCKS, LOG_ROWS};
use stark8::stark::{zk, FORMAT8, T1};

fn fits(log: u32, queries: usize, margin: u32) -> bool {
    BLOCKS * BLOCK + zk::rows(queries, margin) + 1 <= 1 << log
}

#[test]
fn t1_fits_its_2q_plus_7_rows_at_the_base_height() {
    assert_eq!(log_rows_for(T1.queries, T1.zk_margin), LOG_ROWS);
    assert!(fits(LOG_ROWS, T1.queries, T1.zk_margin));
    assert_eq!(log_rows_for(FORMAT8.queries, FORMAT8.zk_margin), LOG_ROWS + 1);
}

#[test]
fn the_height_follows_the_margin() {
    for q in 1..80 {
        for m in [2, 7] {
            let log = log_rows_for(q, m);
            assert!(fits(log, q, m) && (log == LOG_ROWS || !fits(log - 1, q, m)), "q {q} m {m}");
        }
    }
    // At margin 7, 28 queries fill 2^11 exactly (1,984 + 56 + 8 = 2,048);
    // 29 need 2,050 and double, where 2q + 3 still fit.
    assert!(fits(LOG_ROWS, 28, 7) && !fits(LOG_ROWS, 29, 7));
    assert_eq!(log_rows_for(28, 7), LOG_ROWS);
    assert_eq!((log_rows_for(29, 2), log_rows_for(29, 7)), (LOG_ROWS, LOG_ROWS + 1));
}
