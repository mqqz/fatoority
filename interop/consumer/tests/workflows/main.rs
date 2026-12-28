//! The six workflows of an application that issues ZATCA invoices, written against the public
//! API of `fatoora-core` and the documentation only. No request leaves this machine: every
//! client is made with the address of a [`support::Gateway`].
//!
//! The answers of the gateway are made up. Their shape follows ZATCA's API documentation; see
//! `docs/development/` for what is confirmed.
mod clearance;
mod corrections;
mod examples;
mod issuance;
mod onboarding;
mod recovery;
mod renewal;
mod support;
mod time;
