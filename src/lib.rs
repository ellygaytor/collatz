/// Returns the length of the Collatz sequence for the given number.
/// The Collatz sequence is defined as:
///    n -> n/2 (if n is even)
///    n -> 3n + 1 (if n is odd)
///    The sequence ends when the number is 1.
///    (Therefore it cannot return when the number is zero)
pub fn collatz(n: u64) -> u64 {
    assert!(n != 0, "the Collatz sequence is not defined for 0");
    let mut i = u128::from(n);
    let mut count = 0;
    while i != 1 {
        i = if i % 2 == 0 {
            i / 2
        } else {
            i.checked_mul(3)
                .and_then(|x| x.checked_add(1))
                .expect("Collatz value exceeded u128")
        };
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::collatz;

    #[test]
    fn test_20() {
        assert_eq!(collatz(20), 7);
    }

    #[test]
    fn test_1005() {
        assert_eq!(collatz(1005), 67);
    }

    #[test]
    fn test_long() {
        assert_eq!(collatz(9780657630), 1132);
    }

    #[test]
    fn test_overflows_u64() {
        assert_eq!(collatz(12327829503), 543);
    }

    #[test]
    #[should_panic]
    fn test_zero() {
        collatz(0);
    }
}
