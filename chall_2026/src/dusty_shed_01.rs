use std::collections::HashMap;

// Locate contraptions, apparatures, and gizmos quickly by
// find ID of 3 most and least used crates
// and multiplying those 6 ID's (3 each)
fn solve(input: &[u32]) -> (u32, u32) {
    let mut crates_mapper: HashMap<u32, u32> = HashMap::new();

    for number in input.iter() {
        crates_mapper
            .entry(*number)
            .and_modify(|value| *value += 1)
            .or_insert(1);
    }

    let mut most_often = 1;
    let mut least_common = 1;

    for _ in 0..3 {
        let (biggest_crate_id, lowest_crate_id) = find_crates(&crates_mapper);

        most_often *= biggest_crate_id;
        least_common *= lowest_crate_id;

        crates_mapper.remove(&biggest_crate_id);
        crates_mapper.remove(&lowest_crate_id);
    }

    return (most_often, least_common);
}

fn find_crates(crates_map: &HashMap<u32, u32>) -> (u32, u32) {
    let mut biggest_crates = (0, 0);
    let mut lowest_crates = (0, 0);

    for (key, value) in crates_map {
        if *value > biggest_crates.1 {
            biggest_crates = (*key, *value);
        }

        if lowest_crates == (0, 0) {
            lowest_crates = (*key, *value);
        } else if *value < lowest_crates.1 {
            lowest_crates = (*key, *value);
        }
    }

    (biggest_crates.0, lowest_crates.0)
}

pub fn test_case() {
    let inputs = [(
        [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ],
        (186276, 193050),
    )];

    for (input, (biggest_multiply, least_multiply)) in inputs.iter() {
        let (most_often, least_common) = solve(input);
        let is_correct = if most_often == *biggest_multiply && least_common == *least_multiply {
            "Correct"
        } else {
            "Incorrect"
        };

        println!("[{is_correct}] most: {most_often}, least: {least_common}");
    }
}
