//! The agent eval of the end goal (ticket 2524): games an agent is asked
//! to make, as data ([`task`]), graded through the tool contract and cargo
//! alone ([`grade`]), and the reference solutions CI grades on every pull
//! request ([`reference`](mod@reference), ticket 3421), and what an
//! unattended agent is told after a task's words ([`run_line`], ticket
//! 3951), and the scheduled runs of a real agent in CI within a budget
//! ([`budget`], [`plan`], [`agent`], [`run`], [`record`], ticket 2525).
//! `evals/README.md` says what it measures.

// The agent's runs are Linux's (`eval-run` refuses elsewhere): off Linux
// only their tests use these.
#[cfg_attr(not(unix), allow(dead_code))]
pub mod agent;
pub mod budget;
pub mod date;
pub mod grade;
pub mod plan;
pub mod record;
pub mod reference;
#[cfg_attr(not(unix), allow(dead_code))]
pub mod run;
pub mod run_line;
pub mod task;

#[cfg(test)]
mod scheduled_tests;
#[cfg(test)]
mod tests;
