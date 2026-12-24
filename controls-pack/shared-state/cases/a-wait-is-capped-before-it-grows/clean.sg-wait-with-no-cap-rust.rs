fn wait(base: Duration, attempt: u32) -> Duration { base.saturating_mul(2u32.saturating_pow(attempt)).min(CAP) }
