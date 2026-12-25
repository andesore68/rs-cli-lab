// rs-cli-lab (andesore68): Local scratchpad and small experiments.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
