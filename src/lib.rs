pub fn search<'a>(query: &str, contents: &'a str) -> Vec<String> {
    let mut count = 1;
    let mut poem_lines = vec![];

    for line in contents.lines() {
        if line.contains(query) {
            poem_lines.push(format!("line {}: {}", count, line))
        }
        count +=1;
    };

    poem_lines
    
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
            Rust:
            safe, fast, productive.
            Pick three.";
        assert_eq!(vec!["safe, fast, productive."], search(query, contents))
    }
}