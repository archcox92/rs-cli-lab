// rs-cli-lab (archcox92): Minimal dependencies, kept intentionally small.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
