use strum::VariantArray;

char_elements!(
    name: Color,
    derive: (Debug, Clone, Copy, VariantArray, PartialEq, Eq),
    container: Barcode,
    container_derive: (Debug, Clone),
    {
        Red => 'r',
        Orange => 'o',
        Yellow => 'y',
        Green => 'g',
        Blue => 'b',
        Violet => 'v',
    }
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DamagedColor {
    Color(Color),
    Damaged,
}

impl TryFrom<char> for DamagedColor {
    type Error = !;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(Self::Damaged),
            other => Ok(Self::Color(other.try_into()?)),
        }
    }
}

#[derive(Debug, Clone)]
struct DamagedBarcode(Vec<DamagedColor>);

impl DamagedBarcode {
    fn can_be_printed_with(&self, candidate: &Barcode) -> bool {
        self.0.iter().zip(candidate.0.iter().cycle()).all(|(a, b)| {
            match a {
                DamagedColor::Color(color) => color == b,
                DamagedColor::Damaged => true, // damanaged matches any color
            }
        })
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    barcodes: Vec<DamagedBarcode>,
}

pub fn parse(input: &str) -> Input {
    Input {
        barcodes: input
            .lines()
            .map(|line| {
                DamagedBarcode(
                    line.chars()
                        .map(|c| DamagedColor::try_from(c).unwrap())
                        .collect(),
                )
            })
            .collect(),
    }
}

pub fn part_1(#[allow(unused_variables)] input: &Input) -> crate::Output {
    input
        .barcodes
        .iter()
        .map(resolve_barcode_approach_1)
        .sum::<usize>()
        .into()
}

fn resolve_barcode_approach_1(barcode: &DamagedBarcode) -> usize {
    let mut result = None;

    let mut tree: Vec<Vec<Color>> = vec![];

    for color in &barcode.0 {
        let mut new_layer = vec![];
        match color {
            DamagedColor::Color(color) => new_layer.push(*color),
            DamagedColor::Damaged => {
                for color in Color::VARIANTS {
                    new_layer.push(*color);
                }
            }
        }

        tree.push(new_layer);
    }

    'out: for i in 0..(tree.len()) {
        let layers = &tree[0..=i];

        let mut candidates: Vec<Barcode> = layers[0].iter().map(|b| Barcode(vec![*b])).collect();

        for layer in &layers[1..] {
            candidates = candidates
                .iter_mut()
                .flat_map(|candidate| {
                    let mut permutations = vec![];
                    for color in layer {
                        let mut candidate = candidate.clone();
                        candidate.0.push(*color);
                        permutations.push(candidate);
                    }
                    permutations
                })
                .collect();
        }

        for candidate in candidates {
            if barcode.can_be_printed_with(&candidate) {
                result = Some(i + 1);
                break 'out;
            }
        }
    }

    result.expect("bug, barcode can always be printed by barcode-length instruction")
}

fn resolve_barcode_approach_2(barcode: &DamagedBarcode) -> usize {
    for chunksize in 1..=(barcode.0.len()) {
        // A chunk is the beginning of the barcode we try to derive a print instruction
        // from.
        //
        // For each element in the chunk, we look all elements with the same index
        // modulo the chunk size (which will need to be valid for the the same print
        // statement).
        //
        // If all colors in the section match (wildcards can be ignored) then this section
        // can be printed with an instruction
        if (0..chunksize)
            .into_iter()
            .map(|index| {
                // Collect all elements at the same index modulo chunk size
                barcode.0.iter().skip(index).step_by(chunksize).copied()
            })
            .all(|section| {
                let section: Vec<_> = section
                    .into_iter()
                    .filter(|section| *section != DamagedColor::Damaged)
                    .collect();

                // The iterator may be empty at this point (because all elements are wildcards)
                if section.is_empty() {
                    true
                } else {
                    let first = section.first().unwrap();
                    section.iter().all(|elem| elem == first)
                }
            })
        {
            return chunksize;
        }
    }

    unreachable!("bug, barcode can always be printed by barcode-length instruction")
}

pub fn part_2(#[allow(unused_variables)] input: &Input) -> crate::Output {
    let barcode: Vec<DamagedColor> = input
        .barcodes
        .iter()
        .flat_map(|barcode| barcode.0.iter())
        .copied()
        .collect();

    let barcode = DamagedBarcode(barcode);

    resolve_barcode_approach_2(&barcode).into()
}
