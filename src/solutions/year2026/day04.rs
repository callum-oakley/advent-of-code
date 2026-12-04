fn valid_instruction_len(barcode: &str, instruction_len: usize) -> bool {
    for i in 0..instruction_len {
        let mut instruction_colour = '?';
        for barcode_colour in barcode.chars().skip(i).step_by(instruction_len) {
            if barcode_colour != '?' {
                if instruction_colour == '?' {
                    instruction_colour = barcode_colour;
                } else if instruction_colour != barcode_colour {
                    return false;
                }
            }
        }
    }
    true
}

fn min_instruction_len(barcode: &str) -> usize {
    let mut instruction_len = 1;
    while !valid_instruction_len(barcode, instruction_len) {
        instruction_len += 1;
    }
    instruction_len
}

pub fn part1(input: &str) -> usize {
    input.lines().map(min_instruction_len).sum()
}

pub fn part2(input: &str) -> usize {
    min_instruction_len(&input.replace('\n', ""))
}

pub fn tests() {
    assert_eq!(
        part1("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???"),
        16
    );
    assert_eq!(
        part2(concat!(
            "rro??\n",
            "?g\n",
            "?g???\n",
            "??r?????\n",
            "??g?\n",
            "??\n",
            "yy?v?o\n",
            "???v\n",
            "b?g??\n",
            "?y??v?or\n",
            "????r?o\n",
            "??\n",
            "?????\n",
            "?r??v?r\n",
        )),
        16
    );
}
