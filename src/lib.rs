use icu_casemap::CaseMapper; // for better handling of edge cases like turkik letters

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<String> {
    let cm = CaseMapper::new();

    let mut count = 1;
    let mut poem_lines = vec![];
    let folded_query = cm.fold_string(query);
    

    for line in contents.lines() {
        let trimmed_line = line.trim();
        let folded_line = cm.fold_string(line);

        if folded_line.contains(&*folded_query) {
            poem_lines.push(format!("line {}: {}", count, trimmed_line))
        }
        count += 1;
    }

    poem_lines
}

pub fn search_case_sensitive<'a>(query: &str, contents: &'a str) -> Vec<String> {
    let mut count = 1;
    let mut poem_lines = vec![];

    for line in contents.lines() {
        if line.contains(query) {
            poem_lines.push(format!("line {}: {}", count, line.trim()))
        }
        count += 1;
    }

    poem_lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_insensitive() {
        let query = "noBody";
        let contents = "\
            I'm noboDy! Who are you?
            Are you nobody, too?
            Nice to meet another Nobody
            just boom";

        assert_eq!(
            vec![
                "line 1: I'm noboDy! Who are you?",
                "line 2: Are you nobody, too?",
                "line 3: Nice to meet another Nobody"
            ],
            search_case_insensitive(query, contents)
        )
    }

    #[test]
    fn case_sensitive() {
        let query = "nobody";
        let contents = "\
            I'm nobody! Who are you?
            Are you nobody, too?
            just boom";

        assert_eq!(
            vec![
                "line 1: I'm nobody! Who are you?",
                "line 2: Are you nobody, too?"
            ],
            search_case_sensitive(query, contents)
        )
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
