fn solve(test_input: &str) -> u32 {
    let (input, waypoint) = input_parser(
        test_input,
        true, // part one and two has different input
    );

    let mut last_char = 'r';
    let mut current_position: usize = 0; // start from r index position
    let mut sum_step_counts: u32 = 0;

    for character in input.chars() {
        let mut step_count = 0;

        while current_position < waypoint.len() {
            let current_character = waypoint[current_position];
            let is_same_on_zero = current_character == String::from(last_char) && step_count == 0;

            if String::from(character) == current_character && !is_same_on_zero {
                sum_step_counts += step_count;
                last_char = character;
                break;
            }

            step_count += 1;

            if current_position + 1 == waypoint.len() {
                current_position = 0;
            } else {
                current_position += 1;
            }
        }
    }

    return sum_step_counts;
}

fn input_parser(input: &str, use_part_two: bool) -> (String, [&str; 6]) {
    let waypoint = ["r", "o", "y", "g", "b", "v"];

    let parsed_input: String = match use_part_two {
        false => String::from(input),
        true => {
            let mut rearranged_input = String::from("");

            // Let's try to shadowing waypoint.
            // Move `r` to the far right.
            let waypoint = ["o", "y", "g", "b", "v", "r"];

            // Reveresing it make next point should always take
            // the furthest as possible
            for point in waypoint.iter().rev() {
                for character in input.chars() {
                    if String::from(character) == *point {
                        rearranged_input.push(character);
                    }
                }
            }

            rearranged_input
        }
    };

    return (parsed_input, waypoint);
}

pub fn test_case() {
    let inputs = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    for (input, result) in inputs.iter() {
        let actual_result = solve(*input);
        let is_correct = if *result == actual_result {
            "Correct"
        } else {
            "Incorrect"
        };

        println!("[{}] {:.5} -> {actual_result}", is_correct, input);
    }
}
