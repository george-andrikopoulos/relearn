fn wait(base: Duration, attempt: u32) -> Duration { base * 2u32.pow(attempt) }
