mod output;
mod puzzle;

pub use output::Output;

fn main() {
    let input = puzzle::parse(&std::fs::read_to_string("input").expect("input could not be read"));

    match std::env::args().nth(1) {
        Some(s) if s == "1" => println!("part 1: {}", puzzle::part_1(&input)),
        Some(s) if s == "2" => println!("part 2: {}", puzzle::part_2(&input)),
        Some(s) if s == "parse" => println!("parsed: {input:#?}"),
        _ => panic!("specify part"),
    }
}

#[cfg(test)]
mod test {
    use serde::Deserialize;

    use super::puzzle;

    #[derive(Deserialize)]
    struct Example {
        input: String,
        expected_part_1: Option<u64>,
        expected_part_2: Option<u64>,
    }

    fn examples() -> Vec<Example> {
        #[derive(Deserialize)]
        struct Root {
            example: Vec<Example>,
        }

        let root: Root =
            toml::from_str(&std::fs::read_to_string("examples.toml").unwrap()).unwrap();
        root.example
    }

    #[test]
    fn part_1() {
        for example in examples() {
            if let Some(expected) = example.expected_part_1 {
                assert_eq!(
                    puzzle::part_1(&puzzle::parse(example.input.as_str())),
                    expected.into()
                );
            }
        }
    }

    #[test]
    fn part_2() {
        for example in examples() {
            if let Some(expected) = example.expected_part_2 {
                assert_eq!(
                    puzzle::part_2(&puzzle::parse(example.input.as_str())),
                    expected.into()
                );
            }
        }
    }
}
