use std::{cell::RefCell, collections::HashSet};

pub fn solve_part1(input: &str) -> usize {
    let input = input.lines();

    let mut max_instructions = 0;

    for barcode in input {
        let mut length = 1;
        // Admittedly, I did only understand this problem after seeing a
        // visualization of what it meant by generating barcodes
        'finding_instruction_length: loop {
            // This feels pretty evil, but I would like an immutable vector of mutable hashsets
            let buckets = vec![RefCell::new(HashSet::<char>::new()); length];
            for (ind, color) in barcode.chars().enumerate() {
                if color != '?' {
                    buckets[ind % length].borrow_mut().insert(color);
                }
            }

            for bucket in buckets {
                if bucket.borrow().len() > 1 {
                    length += 1;
                    continue 'finding_instruction_length;
                }
            }

            // This feels so evil. Essentially we're using a psuedo goto
            // with the label but this is the best way I can think of doing this
            break;
        }

        max_instructions += length;
    }

    max_instructions
}
