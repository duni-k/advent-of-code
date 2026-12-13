use std::collections::HashMap;

use counter::Counter;

const N_LETTERS: usize = 6;

pub fn part_one(input: &str) -> String {
    let mut distance = 0;
    let mut curr_letter = 'r';
    let nrs = letters_to_nrs();
    for l in input.trim().chars() {
        distance += distance_to_letter(&nrs, &curr_letter, &l);
        curr_letter = l;
    }

    distance.to_string()
}

pub fn part_two(input: &str) -> String {
    let mut distance = 0;
    let mut curr_letter = 'r';
    let mut letters: Counter<char, usize> = Counter::from_iter(input.trim().chars());
    let nrs = letters_to_nrs();

    loop {
        if letters.is_empty() {
            break;
        }
        let mut max_distance = usize::MIN;
        let mut target_letter = None;
        for l in letters.keys() {
            let d = distance_to_letter(&nrs, &curr_letter, l);
            if d >= max_distance || target_letter.is_none() {
                max_distance = d;
                target_letter = Some(l);
            }
        }

        let target_letter = *target_letter.unwrap();
        distance += max_distance;
        letters[&target_letter] -= 1;
        if letters[&target_letter] == 0 {
            letters.remove(&target_letter);
        }
        curr_letter = target_letter;
    }

    distance.to_string()
}

fn letters_to_nrs() -> HashMap<char, usize> {
    HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)])
}

fn distance_to_letter(
    nrs: &HashMap<char, usize>,
    curr_letter: &char,
    target_letter: &char,
) -> usize {
    let d = if nrs[curr_letter] < nrs[target_letter] {
        nrs[target_letter]
    } else {
        N_LETTERS + nrs[target_letter]
    };
    d - nrs[curr_letter]
}
