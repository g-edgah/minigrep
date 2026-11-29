pub fn search_case_sensitive<'a>(query: &str, contents: &'a str) -> Vec<String> {
    let mut count = 1;
    let mut poem_lines = vec![];

    for line in contents.lines() {
        if line.contains(query) {
            poem_lines.push(format!("line {}: {}", count, line.trim()))
        }
        count +=1;
    };

    poem_lines
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<String> {
    let mut count = 1;
    let mut poem_lines = vec![];
    let query = query.to_lowercase();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            poem_lines.push(format!("line {}: {}", count, line.trim()))
        }
        count +=1;
    };

    poem_lines
}

#[cfg(test)]
mod tests {
    use super::*;

    

    #[test]
    fn case_sensitive() {
        let query = "nobody";
        let contents = "\
            I'm nobody! Who are you?
            Are you nobody, too?
            just boom";

        assert_eq!(vec!["line 1: I'm nobody! Who are you?", "line 2: Are you nobody, too?"], search_case_sensitive(query, contents))
    }

    #[test]
    fn case_insensitive() {
        let query = "noBody";
        let contents = "\
            I'm nobody! Who are you?
            Are you nobody, too?
            just boom";

        assert_eq!(vec!["line 1: I'm nobody! Who are you?", "line 2: Are you nobody, too?"], search_case_insensitive(query, contents))
    }

    // #[test]
    // fn one_result() {
    //     let query = "noBody";
    //     let contents = "\
    //         I'm nobody! Who are you?
    //         Are you nobody, too?
    //         just boom";

    //     assert_eq!(vec!["line 1: I'm nobody! Who are you?", "line 2: Are you nobody, too?"], search(query, contents))
    // }

}