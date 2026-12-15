fn main() {
    let mut line_count: u64 = 0;

    let log_example = "INFO Server started.\nERROR Connection failed\nINFO Retrying";

    for line in log_example.lines() {
        println!("{}", line);
        line_count += 1;
    }

    println!("Lines processed: {}", line_count);
}