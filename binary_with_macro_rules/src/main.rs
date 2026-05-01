macro_rules! generate_main {
    (true) => {
        fn main() {
            println!("Hello, world!");
        }
    };
}

generate_main!();
