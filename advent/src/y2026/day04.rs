pub fn part_one(input: &str) -> String {
    input
        .lines()
        .map(find_minimal_instruction_for_barcode)
        .sum::<usize>()
        .to_string()
}

pub fn part_two(input: &str) -> String {
    let barcode = input.chars().filter(|&ch| ch != '\n').collect::<String>();
    find_minimal_instruction_for_barcode(&barcode).to_string()
}

fn find_minimal_instruction_for_barcode(barcode: &str) -> usize {
    let barcode: Vec<char> = barcode.chars().collect();

    for length in 1..barcode.len() {
        if is_subsequence_prefix(&barcode, length) {
            return length;
        }
    }

    barcode.len()
}

fn is_subsequence_prefix(barcode: &[char], prefix_length: usize) -> bool {
    let mut candidate = barcode[..prefix_length].to_vec();

    for chunk in barcode.chunks(prefix_length) {
        for (slot, &actual) in candidate.iter_mut().zip(chunk) {
            if *slot == '?' {
                *slot = actual;
            } else if actual != '?' && *slot != actual {
                return false;
            }
        }
    }

    true
}
