pub fn parse_range(
    range: &str,
    source: &'static str,
    line: &str,
    line_number: usize,
) -> (u32, u32) {
    #[rustfmt::skip]
    macro_rules! err {
        () => {
            panic!("Invalid source line: {}[{}]: {}", SOURCE, line_number, line)
        };
        (prop: $prop: expr, $val: expr) => {
            panic!("Invalid property `{}` = \"{}\", {}[{}]: {}", $prop, $val, source, line_number, line)
        };
    }

    let range = range.trim();

    let result = match range.split_once("..") {
        Some((from, to)) => {
            let from =
                u32::from_str_radix(from, 16).unwrap_or_else(|_| err!(prop: "code:from", from));
            let to = u32::from_str_radix(to, 16).unwrap_or_else(|_| err!(prop: "code:to", to));

            (from, to)
        }
        None => {
            let cp = u32::from_str_radix(range, 16).unwrap_or_else(|_| err!(prop: "code", range));

            (cp, cp)
        }
    };

    result
}
