use std::{
    collections::{HashSet, VecDeque},
    fmt::Write as _,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Digit(u8);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Digits(Vec<Digit>);

impl Digits {
    fn to_u64(&self) -> u64 {
        self.0
            .iter()
            .enumerate()
            .map(|(i, elem)| {
                u64::from(elem.0)
                    .checked_mul(
                        10_u64.pow(
                            self.0
                                .len()
                                .checked_sub(i.checked_add(1).unwrap())
                                .unwrap()
                                .try_into()
                                .unwrap(),
                        ),
                    )
                    .unwrap()
            })
            .sum()
    }

    fn to_u16(&self) -> u16 {
        self.0
            .iter()
            .enumerate()
            .map(|(i, elem)| {
                u16::from(elem.0)
                    .checked_mul(
                        10_u16.pow(
                            self.0
                                .len()
                                .checked_sub(i.checked_add(1).unwrap())
                                .unwrap()
                                .try_into()
                                .unwrap(),
                        ),
                    )
                    .unwrap()
            })
            .sum()
    }

    fn from_u64(value: u64) -> Self {
        Self(
            value
                .to_string()
                .chars()
                .map(|c| Digit(c.to_digit(10).unwrap().try_into().unwrap()))
                .collect(),
        )
    }
}

#[derive(Debug, Clone)]
enum Instruction {
    Append(Digit),
    Mul(Digit),
    Div(Digit),
    Replace { from: Digit, to: Digit },
    Oct,
    Bksp,
}

impl Instruction {
    fn apply(&self, state: &mut Digits) {
        match self {
            Self::Append(digit) => match &state.0[..] {
                &[Digit(0)] => state.0[0] = *digit,
                _ => {
                    state.0.push(*digit);
                }
            },
            Self::Mul(mul) => {
                let value = state.to_u64().checked_mul(u64::from(mul.0)).unwrap();
                *state = Digits::from_u64(value);
            }
            Self::Div(div) => {
                let value = state.to_u64().checked_div(u64::from(div.0)).unwrap();
                *state = Digits::from_u64(value);
            }
            Self::Replace { from, to } => state.0.iter_mut().for_each(|digit| {
                if digit == from {
                    *digit = *to;
                }
            }),
            Self::Oct => {
                let value = state.to_u64();

                let mut oct_s = String::new();
                write!(&mut oct_s, "{value:o}").unwrap();
                *state = Digits(
                    oct_s
                        .chars()
                        .map(|c| Digit(c.to_digit(10).unwrap().try_into().unwrap()))
                        .collect(),
                );
            }
            Self::Bksp => {
                state.0.pop();
                if state.0.is_empty() {
                    *state = Digits(vec![Digit(0)]);
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    instructions: Vec<Instruction>,
}

pub fn parse(#[allow(unused_variables)] input: &str) -> Input {
    Input {
        instructions: input
            .trim()
            .split(' ')
            .map(|s| s.strip_prefix('[').unwrap())
            .map(|s| s.strip_suffix(']').unwrap())
            .map(|s| match s {
                "oct" => Instruction::Oct,
                "bksp" => Instruction::Bksp,
                s => {
                    if let Some(digit) = s.strip_prefix('*') {
                        Instruction::Mul(Digit(digit.parse::<u8>().unwrap()))
                    } else if let Some(digit) = s.strip_prefix('/') {
                        Instruction::Div(Digit(digit.parse::<u8>().unwrap()))
                    } else if let Some(s) = s.split_once("->") {
                        Instruction::Replace {
                            from: Digit(s.0.parse::<u8>().unwrap()),
                            to: Digit(s.1.parse::<u8>().unwrap()),
                        }
                    } else {
                        Instruction::Append(Digit(s.parse::<u8>().unwrap()))
                    }
                }
            })
            .collect(),
    }
}

fn apply_instructions(ops: &[Instruction]) -> u64 {
    let mut state = Digits(vec![Digit(0)]);

    for instruction in ops {
        instruction.apply(&mut state);
    }

    state.to_u64()
}

pub fn part_1(#[allow(unused_variables)] input: &Input) -> crate::Output {
    let mut reachable_numbers = HashSet::new();

    for chunksize in 1..=3 {
        let combinations =
            helpers::combinatorics::get_all_combinations(chunksize, &input.instructions);

        for combination in combinations {
            let result = apply_instructions(&combination);
            reachable_numbers.insert(result);
        }
    }

    reachable_numbers.into_iter().sum::<u64>().into()
}

pub fn part_2(#[allow(unused_variables)] input: &Input) -> crate::Output {
    // We have a tree where each node is an instruction. Each nodes has one child for
    // each possible instruction.
    //
    // When we reach a number >= 10000, we do not descent further and dicard that node.
    let mut queue = VecDeque::new();
    let state = Digits(vec![Digit(0)]);
    queue.push_front(state);

    let instructions = &input.instructions;
    let mut reached = HashSet::new();

    while let Some(state) = queue.pop_front() {
        println!("{}", queue.len());
        reached.insert(state.to_u16());

        for instruction in instructions {
            let mut state = state.clone();
            instruction.apply(&mut state);
            if state.0.len() <= 4 {
                let val = state.to_u16();
                if !reached.contains(&val) {
                    queue.push_back(state);
                }
            }
        }
    }

    reached.iter().map(|s| u64::from(*s)).sum::<u64>().into()
}
