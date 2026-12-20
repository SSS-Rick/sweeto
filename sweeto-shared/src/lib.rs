//! Sweeto shared domain types.
//!
//! Pure logic + wire-serialisable models shared by the API and (later) the
//! client apps. No I/O lives here: the order state machine, money handling
//! and total computation are the testable heart of the business rules.
