fn main() {
    println!("cargo::rerun-if-changed=csrc");
    cc::Build::new().file("csrc/ring.c").compile("ring");
}
