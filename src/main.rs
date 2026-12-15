use std::println;

#[derive(PartialEq, Debug, Clone, Copy)]
enum LogLevel {
    Info,
    Warn,
    Error,
    Debug,
    Unknown,
}

#[derive(Default)]
struct LogStats {
    info: u64,
    warn: u64,
    error: u64,
    debug: u64,
    unknown: u64
}

impl LogStats {
    fn total(&self) -> u64 {
        self.info + self.warn + self.error + self.debug + self.unknown
    }

    fn record(&mut self, log_level: LogLevel) {
        match log_level {
            LogLevel::Debug => self.debug += 1,
            LogLevel::Error => self.error += 1,
            LogLevel::Info => self.info += 1,
            LogLevel::Unknown => self.unknown += 1,
            LogLevel::Warn => self.warn += 1,
        }
    }
}

fn main() {
    let mut stats = LogStats::default();
    let log_example = "INFO Server started.\nERROR Connection failed\nINFO Retrying";

    for line in log_example.lines() {
        let log_level = get_log_level(line);
        stats.record(log_level);
        println!("log level: {:?}", log_level);

        println!("{}", line);
    }

    println!("Total: {}", stats.total());
    println!("Info: {}", stats.info);
    println!("Warn: {}", stats.warn);
    println!("Error: {}", stats.error);
    println!("Debug: {}", stats.debug);
    println!("Unknown: {}", stats.unknown);

}

fn get_log_level(log: &str) -> LogLevel {
    let starting = log.split_whitespace().next();
    match starting {
        Some("ERROR") => LogLevel::Error,
        Some("INFO") => LogLevel::Info,
        Some("WARN") => LogLevel::Warn,
        Some("DEBUG") => LogLevel::Debug,
        Some(_) => LogLevel::Unknown,
        None => LogLevel::Unknown
    }
}

// TESTS BEGIN
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_parsing_log_level() {
        let cases = [
            ("ERROR failed", LogLevel::Error),
            ("INFO some info", LogLevel::Info),
            ("WARN some warning", LogLevel::Warn),
            ("ERRORLESS", LogLevel::Unknown),
            ("DEBUG some debug", LogLevel::Debug),
            ("", LogLevel::Unknown),
        ];

        for (input, expected) in cases {
            assert_eq!(get_log_level(input), expected, "Input: {input}");
        }
    }
}
// TEST END
