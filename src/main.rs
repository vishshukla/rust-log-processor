fn main() {
    let mut line_count: u64 = 0;
    let mut error_count: u64 = 0;

    let log_example = "INFO Server started.\nERROR Connection failed\nINFO Retrying";

    for line in log_example.lines() {

        let _test: &str = "Hello";
        if is_error(line) {
            error_count += 1;
        }

        println!("{}", line);
        line_count += 1;
    }

    println!("Lines processed: {}\nErrors found: {}", line_count, error_count);
}


fn is_error(line: &str) -> bool {
    line.starts_with("ERROR")
}