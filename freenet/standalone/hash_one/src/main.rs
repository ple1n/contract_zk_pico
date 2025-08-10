#![no_main]

use p3_field::{FieldAlgebra, PrimeField32};
use p3_symmetric::Permutation;
use pico_patch_libs::syscall_poseidon2_permute;
use pico_sdk::io::{commit, commit_bytes, read_as};
use pico_vm::{
    compiler::recursion::circuit::hash::{FieldHasher, Posedion2FieldHasherVariable},
    configs::{self, config::StarkGenericConfig, stark_config::KoalaBearPoseidon2},
    primitives::{poseidon2_kb_hasher, PicoPoseidon2KoalaBear, Poseidon2Init},
};
pico_sdk::entrypoint!(main);

pub type F = <KoalaBearPoseidon2 as StarkGenericConfig>::Val;

pub fn main() {
    // Read inputs `n` from the environment
    let n: F = read_as();
    let rounds: u32 = read_as();
    let mut buf = [F::ZERO; 16];
    buf[0] = n;

    for _ in 0..rounds {
        #[cfg(not(target_os = "zkvm"))]
        {
            let p2 = KoalaBearPoseidon2::init();
            p2.permute_mut(&mut buf);
        }
        #[cfg(target_os = "zkvm")]
        permute(&mut buf);
        commit(&buf);
    }

}

pub fn calc_non_zk(n: F) -> [F; 16] {
    let mut buf = [F::ZERO; 16];
    buf[0] = n;
    let p2 = KoalaBearPoseidon2::init();
    p2.permute_mut(&mut buf);
    buf
}

/// Calls the syscall to permute the buffer in place.
pub fn permute(buf: &mut [F; 16]) {
    let mut out = [0_u32; 16];
    unsafe {
        syscall_poseidon2_permute(
            &buf.map(|f| f.as_canonical_u32()) as *const _,
            &mut out as *mut _,
        );
    }
    *buf = out.map(F::from_wrapped_u32);
}
