/// Returns all combinations for `size` for elements in `input`.
///
///
/// ```rust
/// # use helpers::combinatorics::get_all_combinations;
/// let combinations = get_all_combinations(2, &[1, 2, 3]);
///
/// assert_eq!(
///     combinations,
///     [
///         [1, 1],
///         [1, 2],
///         [1, 3],
///         [2, 1],
///         [2, 2],
///         [2, 3],
///         [3, 1],
///         [3, 2],
///         [3, 3]
///     ]
/// )
/// ```
///
/// Empty input gives empty output:
///
///
/// ```rust
/// # use helpers::combinatorics::get_all_combinations;
/// let combinations = get_all_combinations::<u8>(2, &[]);
///
/// assert!(combinations.is_empty())
/// ```
///
/// A zero length also always gives empty combinations:
///
/// ```
/// # use helpers::combinatorics::get_all_combinations;
/// let combinations = get_all_combinations(0, &[1, 2, 3]);
///
/// assert!(combinations.is_empty())
/// ```
///
/// A length of `1` just returns the input as separate elements:
///
/// ```
/// # use helpers::combinatorics::get_all_combinations;
/// let combinations = get_all_combinations(1, &[1, 2, 3]);
///
/// assert_eq!(
///     combinations,
///     [[1], [2], [3]],
/// )
/// ```
///
pub fn get_all_combinations<T: Clone>(size: usize, input: &[T]) -> Vec<Vec<T>> {
    if size == 0 {
        vec![]
    } else {
        (1..std::cmp::max(size, 1)).fold(
            // start with just the vector
            input.iter().map(|i| vec![i.clone()]).collect(),
            // at each iteration, append each element of `input` to each element
            // in the accumulator
            |acc, _| {
                acc.into_iter()
                    .flat_map(|elem| {
                        input.iter().map(move |i| {
                            let mut elem = elem.clone();
                            elem.push(i.clone());
                            elem
                        })
                    })
                    .collect()
            },
        )
    }
}
