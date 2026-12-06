fn main() {
    println!("Hello, world!");
}

pub fn is_valid(card_number: u64) -> bool {
    if card_number / 100 == 0 {
        return false;
    }

    let mut c_value = card_number;
    let mut index = 0;
    let mut sum = 0;

    while c_value != 0 {
        let digit = c_value % 10;
        if index % 2 == 0 {
            sum += digit;
        } else {
            let mut double = digit * 2;
            if double > 9 {
                double -= 9;
            }
            sum += double;
        }
        index += 1;
        c_value /= 10;
    }

    sum % 10 == 0
}

mod test {
    use crate::is_valid;

    #[test]
    fn is_valid_card_number() {
        let test_cases = vec![
            (79927398713, true),
            (379354508162306, true),
            (4388576018402626, false),
            (100, false),
            (u64::MAX, false),
            (0, false),
            (1000, false),
        ];
        for (v, e) in test_cases {
            assert_eq!(is_valid(v), e);
        }
    }
}
