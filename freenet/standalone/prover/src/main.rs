use std::{fs, time::Instant};

use p3_field::FieldAlgebra;
use pico_sdk::{client::DefaultProverClient, init_logger};
use pico_vm::{configs::{config::StarkGenericConfig, stark_config::KoalaBearPoseidon2}, primitives::consts::DIGEST_SIZE};

pub type InType = <KoalaBearPoseidon2 as StarkGenericConfig>::Val;
fn main() {
    // Initialize logger
    init_logger();

    // Load the ELF file
    let elf = load_elf("standalone/hash_one/elf/riscv32im-pico-zkvm-elf");

    println!("elf length: {}", elf.len());

    // Initialize the prover client
    let client = DefaultProverClient::new(&elf);
    let mut stdin_builder = client.new_stdin_builder(); // Shared instance

    // Set up input and generate proof
    let n = 100u32;
    let n: InType = FieldAlgebra::from_wrapped_u32(n);
    stdin_builder.write(&n);
    stdin_builder.write(&32);
    let time = Instant::now();

    // Generate proof
    let proof = client
        .prove_fast(stdin_builder)
        .expect("Failed to generate proof");
    let proving_time = Instant::now() - time;

    // Decodes public values from the proof's public value stream.
    let public_buffer = proof.pv_stream.unwrap();
    let hash: [InType; DIGEST_SIZE] = bincode::deserialize(&public_buffer).unwrap();
    // Verify the public values
    println!("time {:?}", proving_time.as_secs());

    dbg!(hash);

}

pub fn load_elf(path: &str) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|err| {
        panic!("Failed to load ELF file from {}: {}", path, err);
    })
}

