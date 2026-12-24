//! packnet IN OUT: the bytes of IN as a compressed Rust module, WEIGHTS.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).expect("in");
    let ((lag, shift), _) = cg_packer::best_context(&data, [0u16, 1, 32, 64]);
    let module = cg_packer::rust_module_compressed(&data, lag, shift, "WEIGHTS", "a fit of E218").expect("module");
    println!("lag {lag} shift {shift}: {} characters", module.encode_utf16().count());
    std::fs::write(&args[2], module).expect("out");
}
