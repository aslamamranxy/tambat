pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn valid_version() {
        let v = version();
        let count = v.split('.').count();

        assert_eq!(count, 3);
    }
}
