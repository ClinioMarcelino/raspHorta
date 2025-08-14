// PARA O CROSS COMPILE PARA A RPI ZERO 2W (PI OS LITE 32 bits)

// rustup target add armv7-unknown-linux-gnueabihf (adiciona o target a buildtree do rustc)
// sudo apt install gcc-arm-linux-gnueabihf (instala o compilador gcc->arm)
// cargo install cross (“Zero setup” cross compilation and “cross testing” of Rust crates)

// compilar             compilar e rodar localmente 
// cargo build          cargo run

// compilar para RPI 
// cross build --target armv7-unknown-linux-gnueabihf --release


fn main() {
    println!("Hello, world!");
}
