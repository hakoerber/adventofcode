use std::collections::{HashMap, hash_map::Entry};

use rulinalg::{matrix::Matrix, vector::Vector};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum LightState {
    On,
    Off,
}

impl LightState {
    fn toggle(&mut self) -> Self {
        match self {
            Self::On => Self::Off,
            Self::Off => Self::On,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Lights(Vec<LightState>);

impl Lights {
    fn apply_button(&mut self, button: &Button) {
        for toggle in &button.toggles {
            self.0[*toggle] = self.0[*toggle].toggle()
        }
    }
}

#[derive(Debug, Clone)]
struct Button {
    toggles: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct Machine {
    desired_indicators: Lights,
    buttons: Vec<Button>,
    joltage_requirements: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct Input {
    machines: Vec<Machine>,
}

pub fn parse(input: &str) -> Input {
    Input {
        machines: input
            .lines()
            .map(|line| {
                let mut segments: Vec<&str> = line.split_whitespace().collect();
                let target_indicator_lights = {
                    let segment = segments.remove(0);
                    let segment = &segment[1..(segment.len() - 1)];
                    Lights(
                        segment
                            .chars()
                            .map(|c| match c {
                                '.' => LightState::Off,
                                '#' => LightState::On,
                                _ => panic!("unknown light state {c}"),
                            })
                            .collect(),
                    )
                };

                let joltage_requirements = {
                    let segment = segments.pop().unwrap();
                    let segment = &segment[1..(segment.len() - 1)];
                    segment
                        .split(',')
                        .map(|c| c.parse::<usize>().unwrap())
                        .collect()
                };

                let buttons = segments
                    .iter()
                    .map(|segment| {
                        let segment = &segment[1..(segment.len() - 1)];
                        Button {
                            toggles: segment
                                .split(',')
                                .map(|c| c.parse::<usize>().unwrap())
                                .collect(),
                        }
                    })
                    .collect();

                Machine {
                    joltage_requirements,
                    desired_indicators: target_indicator_lights,
                    buttons,
                }
            })
            .collect(),
    }
}

impl Machine {
    fn find_best_button_presses(&self) -> usize {
        fn inner<'a>(
            // the path we took to get here
            path: &[Button],
            // the buttons we can press
            buttons: &[Button],
            // a store of all the states we've seen before
            all_states: &'a mut HashMap<Lights, usize>,
            // the current state of the lights
            state: Lights,
            // the state we look for
            desired_state: &Lights,
        ) -> Option<usize> {
            // println!("=================================================");
            // println!("current path: {path:?}");
            // println!("current path: {state:?}");
            // println!("states: {all_states:?}");
            let current_len = path.len();

            if state == *desired_state {
                return Some(current_len);
            }

            match all_states.entry(state.clone()) {
                Entry::Occupied(mut entry) => {
                    // println!("seen this state before!");
                    if *entry.get() <= current_len {
                        // better path already seen
                        // println!("and i know a better way with len {}!", entry.get());
                        return None;
                    } else {
                        // we're actually better than a previous path that led to the same state
                        // println!("... but it's worse");
                        entry.insert(current_len);
                    }
                }
                Entry::Vacant(entry) => {
                    // state never seen before
                    entry.insert(current_len);
                }
            }

            // try all the buttons, select the best path
            let mut path_lenghts: Vec<usize> = vec![];
            for button in buttons {
                let new_state = {
                    let mut state = state.clone();
                    state.apply_button(&button);
                    state
                };

                let new_path = {
                    let mut path = path.to_vec();
                    path.push(button.clone());
                    path
                };

                if let Some(len) = inner(&new_path, buttons, all_states, new_state, desired_state) {
                    path_lenghts.push(len);
                }
            }

            path_lenghts.into_iter().min()
        }

        inner(
            &[],
            &self.buttons,
            &mut HashMap::new(),
            Lights(vec![LightState::Off; self.desired_indicators.0.len()]),
            &self.desired_indicators,
        )
        .unwrap()
    }

    fn find_best_button_presses_for_joltage(&self) -> usize {
        //! linear equation
        //!
        //! coefficients: button (0 or 1)
        //!
        //! e.g.: joltage: 3,5,4,7
        //! buttons: (3) (1,3) (2) (2,3) (0,2) (0,1)
        //!
        //! put it into a matrix:
        //!
        //!                 ┌    ┐
        //! ┌             ┐ │ x1 │ ┌   ┐
        //! │ 0 0 0 0 1 1 │ │ x2 │ │ 3 │
        //! │ 0 1 0 0 0 1 │ │ x3 │ │ 5 │
        //! │ 0 0 1 1 1 0 │ │ x4 │ │ 4 │
        //! │ 1 1 0 1 0 0 │ │ x5 │ │ 7 │
        //! └             ┘ │ x1 │ └   ┘
        //!                 └    ┘
        let mut v = vec![0.0_f64; 4 * 6];
        for (col, button) in self.buttons.iter().enumerate() {
            for toggle in &button.toggles {
                let row = *toggle;
                v[row * 4 + col] = 1.0;
            }
        }

        let a = Matrix::new(4, 6, v);

        let b = Vector::new(
            self.joltage_requirements
                .iter()
                .map(|i| *i as f64)
                .collect::<Vec<f64>>(),
        );

        println!("{a:?}");
        println!("{b:?}");

        let x = a.solve(b).unwrap();

        println!("{x:?}");

        // let x = a.solve_into(b).unwrap();

        0
    }
}

pub fn part_1(#[allow(unused_variables)] input: &Input) -> crate::Output {
    input
        .machines
        .iter()
        .map(|machine| machine.find_best_button_presses())
        .enumerate()
        .inspect(|(i, _v)| println!("{i}"))
        .map(|(_i, v)| v)
        .sum::<usize>()
        .into()
}

pub fn part_2(#[allow(unused_variables)] input: &Input) -> crate::Output {
    input
        .machines
        .iter()
        .map(|machine| machine.find_best_button_presses_for_joltage())
        .enumerate()
        .take(1)
        .inspect(|(i, _v)| println!("{i}"))
        .map(|(_i, v)| v)
        .sum::<usize>()
        .into()
}

#[cfg(test)]
pub const EXAMPLE_RESULTS: [Option<crate::Output>; 2] =
    [Some(crate::Output::Int(7)), Some(crate::Output::Int(1))];
