pub fn is_armstrong_number(num: u32) -> bool {
    if num == 0 {
        return true;
    }
    let digits = get_digits(num);
    let mut powered_sum: u32 = 0;
    let digits_length: u32 = digits.len() as u32;

    for digit in digits {
        if let Some(p) = powered_sum.checked_add(digit.pow(digits_length)) {
            powered_sum = p;
        } else {
            return false;
        }
    }

    powered_sum == num
}

fn get_digits(mut num: u32) -> Vec<u32> {
    let mut digits = Vec::new();

    while num > 0 {
        digits.push(num % 10);
        num /= 10;
    }

    digits
}
