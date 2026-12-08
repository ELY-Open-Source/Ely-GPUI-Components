//! Work counted for the tests that bound growth: the loops a linear bound rests on add their steps, so no test reads a clock.

#[cfg(test)]
thread_local! {
    static STEPS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Adds `n` steps of work on this thread; outside tests it does nothing.
#[inline(always)]
pub(crate) fn step(n: usize) {
    #[cfg(test)]
    STEPS.set(STEPS.get() + n as u64);
    #[cfg(not(test))]
    let _ = n;
}

/// The steps `run` takes.
#[cfg(test)]
pub(crate) fn steps(run: impl FnOnce()) -> u64 {
    let start = STEPS.get();
    run();
    STEPS.get() - start
}

/// Four times the input in under eight times the work: a quadratic change takes sixteen.
#[cfg(test)]
pub(crate) fn linear(small: impl FnOnce(), large: impl FnOnce()) {
    let (small, large) = (steps(small), steps(large));
    assert!(small > 0, "the work under test counts no steps");
    assert!(large < small * 8, "{small} steps then {large}");
}
