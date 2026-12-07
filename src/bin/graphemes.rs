use una_bakery::data;

macro_rules! unwrap {
    ($e: expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => {
                println!("error: {}", e);
                std::process::exit(-1);
            }
        }
    };
}

fn main() {
    // let ucd = unwrap!(data::ucd());

    let gb = unwrap!(data::grapheme_break_property());
    let tests = unwrap!(data::grapheme_break_test());
}
