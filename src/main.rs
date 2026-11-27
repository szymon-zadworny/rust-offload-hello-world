#![feature(gpu_offload)]
#![cfg_attr(target_arch = "nvptx64", feature(stdarch_nvptx, abi_gpu_kernel))]
#![no_std]
#![no_main]

use core::ffi::{c_char, c_int};
use core::offload::offload_kernel;

use panic_halt as _;

const ALLOC_SZ: usize = 1024;
const GROUP_SZ: usize = 16;

#[cfg(target_arch = "nvptx64")]
use core::arch::nvptx::*;

#[offload_kernel]
fn vector_add(sum: &mut [i32; ALLOC_SZ], v1: &[i32; ALLOC_SZ], v2: &[i32; ALLOC_SZ]) {
    let n = sum.len();
    let i = unsafe { (_thread_idx_x() + _block_idx_x() * _block_dim_x()) as usize };
    sum[i] = v1[i] + v2[i];
}

#[cfg(target_os = "linux")]
#[unsafe(no_mangle)]
pub extern "C" fn main(_argc: c_int, _argv: *const *const c_char) -> c_int {
    let mut v1 = [0i32; ALLOC_SZ];
    let mut v2 = [0i32; ALLOC_SZ];
    let mut sum = [0i32; ALLOC_SZ];

    for i in 0..ALLOC_SZ {
        v1[i] = i as i32;
        v2[i] = (ALLOC_SZ - i) as i32;
    }

    core::offload::offload! {
        kernel = vector_add,
        workgroup_dim = [(ALLOC_SZ / GROUP_SZ) as u32, 1, 1],
        thread_dim = [GROUP_SZ as u32, 1, 1],
        args = (
            &mut sum,
            &v1,
            &v2,
        ),
    }

    for i in 0..sum.len() {
        assert_eq!(sum[i], 1024);
        unsafe {
            libc::printf(c"%d ".as_ptr(), sum[i] as c_int);
        }
    }

    unsafe {
        libc::printf(c"\n".as_ptr());
    }

    return 0;
}
