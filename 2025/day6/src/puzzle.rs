use crate::helpers::Grid;

#[derive(Debug, Clone, Copy)]
pub enum Operator {
    Add,
    Mul,
}

#[derive(Debug, Clone)]
pub struct Problem {
    operator: Operator,
    numbers: Vec<usize>,
}

impl Problem {
    fn solve(&self) -> usize {
        self.numbers
            .iter()
            .copied()
            .reduce(|a, b| match self.operator {
                Operator::Add => a + b,
                Operator::Mul => a * b,
            })
            .unwrap()
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    problems: Vec<Problem>,
}

#[derive(Debug, Clone)]
pub struct Input2 {
    problems: Vec<Problem>,
}

pub fn parse2(input: &str) -> Input2 {
    let mut start_indices = vec![];
    let mut lines = input.lines().collect::<Vec<&str>>();
    let mut operators = vec![];

    for (i, c) in lines
        .pop()
        .unwrap()
        .char_indices()
        .filter(|(_i, c)| !c.is_whitespace())
    {
        operators.push(match c {
            '+' => Operator::Add,
            '*' => Operator::Mul,
            _ => panic!("unknown operator {c}"),
        });
        start_indices.push(i);
    }

    let grid = lines
        .into_iter()
        .map(|line| line.chars().collect())
        .collect::<Grid<char>>();

    let count = operators.len();
    let mut all_numbers = vec![vec![]; count];

    for (i, index) in start_indices.iter().enumerate() {
        let start_x = *index;
        let end_x = start_indices
            .get(i + 1)
            .copied()
            .map_or_else(|| grid.width(), |x| x - 1);

        let subgrid = grid.subgrid_copy(start_x..end_x, 0..grid.height());

        for column in subgrid.cols() {
            let digits: Vec<usize> = column
                .iter()
                .filter(|c| !c.is_whitespace())
                .map(|c| c.to_digit(10).unwrap() as usize)
                .collect();

            let mut acc: usize = 0;
            for (i, digit) in digits.into_iter().rev().enumerate() {
                acc += digit * 10_usize.pow(u32::try_from(i).unwrap());
            }

            all_numbers[i].push(acc);
        }
    }

    let problems = {
        let mut problems = Vec::new();
        for (i, numbers) in all_numbers.into_iter().enumerate() {
            problems.push(Problem {
                operator: operators[i],
                numbers,
            });
        }
        problems
    };

    Input2 { problems }
}

pub fn parse(input: &str) -> Input {
    let mut lines = input.lines().collect::<Vec<&str>>();
    let operators = lines
        .pop()
        .unwrap()
        .split_ascii_whitespace()
        .map(|op| match op {
            "+" => Operator::Add,
            "*" => Operator::Mul,
            _ => panic!("unknown operator {op}"),
        })
        .collect::<Vec<Operator>>();

    let count = operators.len();
    let mut all_numbers = vec![vec![]; count];

    for line in lines {
        let numbers = line.split_ascii_whitespace();
        for (i, number) in numbers.enumerate() {
            all_numbers[i].push(number.parse::<usize>().unwrap());
        }
    }

    let problems = {
        let mut problems = Vec::new();
        for (i, numbers) in all_numbers.into_iter().enumerate() {
            problems.push(Problem {
                operator: operators[i],
                numbers,
            });
        }
        problems
    };

    Input { problems }
}

pub fn part_1(input: &Input) -> crate::Output {
    input
        .problems
        .iter()
        .map(|problem| problem.solve())
        .sum::<usize>()
        .into()
}

pub fn part_2(input: &Input2) -> crate::Output {
    input
        .problems
        .iter()
        .map(|problem| problem.solve())
        .sum::<usize>()
        .into()
}

#[cfg(test)]
pub const EXAMPLE_RESULTS: [Option<crate::Output>; 2] = [
    Some(crate::Output::Int(4277556)),
    Some(crate::Output::Int(3263827)),
];
