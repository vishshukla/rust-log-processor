#[derive(PartialEq, Debug)]
enum LogLevel {
    Info,
    Warn,
    Error,
    Debug,
    Unknown,
}

fn main() {
    let mut line_count: u64 = 0;
    let mut error_count: u64 = 0;

    let log_example = "INFO Server started.\nERROR Connection failed\nINFO Retrying";

    for line in log_example.lines() {
        let log_level = get_log_level(line);

        if log_level == LogLevel::Error {
            error_count += 1;
        }

        println!("{}", line);
        line_count += 1;
    }

    println!(
        "Lines processed: {}\nErrors found: {}",
        line_count, error_count
    );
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
    use std::assert_eq;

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
