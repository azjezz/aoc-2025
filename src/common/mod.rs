pub(crate) const fn calculate_width(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            return i;
        }

        i += 1;
    }

    i
}

pub(crate) const fn calculate_height(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut lines = 0;
    let mut has_chars = false;

    while i < bytes.len() {
        if bytes[i] == b'\n' {
            lines += 1;
            has_chars = false;
        } else {
            has_chars = true;
        }
        i += 1;
    }

    if has_chars { lines + 1 } else { lines }
}

pub(crate) const fn calculate_columns(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut count = 0;
    let mut in_word = false;

    while i < bytes.len() {
        let b = bytes[i];

        if b == b'\n' {
            break;
        }

        if b != b' ' {
            if !in_word {
                count += 1;
                in_word = true;
            }
        } else {
            in_word = false;
        }

        i += 1;
    }

    count
}

pub(crate) const fn pow(base: usize, exp: u32) -> usize {
    let mut res = 1;
    let mut i = 0;
    while i < exp {
        res *= base;
        i += 1;
    }
    res
}

pub(crate) const fn digits(n: usize) -> u32 {
    if n == 0 {
        return 1;
    }
    let mut count = 0;
    let mut temp = n;
    while temp > 0 {
        temp /= 10;
        count += 1;
    }
    count
}
