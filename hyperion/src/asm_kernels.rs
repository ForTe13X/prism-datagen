//! Hand-written x86-64 AVX-512F + AVX2 + FMA Assembly Kernels (`core::arch::global_asm!`)
//! with runtime CPUID dispatch and portable AArch64/scalar fallback.
//!
//! Strictly obeys Win64 and SysV AMD64 ABIs:
//!   - `dist_sq_avx512`, `dist_sq_avx2`, `l1_dist_avx2` touch ONLY `zmm0..zmm3` / `ymm0..ymm3`
//!     (100% caller-saved on BOTH Windows x64 and Linux/macOS SysV AMD64 — zero callee-save overhead!).
//!   - `pearson_avx2` saves/restores `xmm6, xmm7` on Win64 stack frame for 5-accumulator single-pass FMA!

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdTier {
    Avx512F,
    Avx2Fma,
    PortableScalar,
}

impl SimdTier {
    pub fn label(self) -> &'static str {
        match self {
            SimdTier::Avx512F => "x86-64 ASM (AVX-512F + FMA)",
            SimdTier::Avx2Fma => "x86-64 ASM (AVX2 + FMA)",
            SimdTier::PortableScalar => "Portable Rust Scalar",
        }
    }
}

pub fn detected_simd_tier() -> SimdTier {
    use std::sync::atomic::{AtomicU8, Ordering};
    static CACHED: AtomicU8 = AtomicU8::new(0);
    match CACHED.load(Ordering::Relaxed) {
        3 => return SimdTier::Avx512F,
        2 => return SimdTier::Avx2Fma,
        1 => return SimdTier::PortableScalar,
        _ => {}
    }
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f")
            && std::arch::is_x86_feature_detected!("fma")
        {
            CACHED.store(3, Ordering::Relaxed);
            return SimdTier::Avx512F;
        }
        if std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("fma")
        {
            CACHED.store(2, Ordering::Relaxed);
            return SimdTier::Avx2Fma;
        }
    }
    CACHED.store(1, Ordering::Relaxed);
    SimdTier::PortableScalar
}

// ============================================================================
// Hand-Written x86-64 Assembly (Win64 ABI: rcx, rdx, r8, r9)
// ============================================================================
#[cfg(all(target_arch = "x86_64", windows))]
core::arch::global_asm!(
    r#"
    .section .text
    .p2align 4
    .globl prism_ga_dist_sq_avx512
prism_ga_dist_sq_avx512:
    # Win64: rcx = *const f64 (a), rdx = *const f64 (b), r8 = usize (n)
    vxorpd zmm0, zmm0, zmm0
    xor rax, rax
    mov r9, r8
    and r9, -8
    jz 2f
1:
    vmovupd zmm1, [rcx + rax*8]
    vsubpd zmm1, zmm1, [rdx + rax*8]
    vfmadd231pd zmm0, zmm1, zmm1
    add rax, 8
    cmp rax, r9
    jb 1b
    vextractf64x4 ymm1, zmm0, 1
    vaddpd ymm0, ymm0, ymm1
    vextractf128 xmm1, ymm0, 1
    vaddpd xmm0, xmm0, xmm1
    vhaddpd xmm0, xmm0, xmm0
2:
    cmp rax, r8
    jae 4f
3:
    vmovsd xmm1, [rcx + rax*8]
    vsubsd xmm1, xmm1, [rdx + rax*8]
    vfmadd231sd xmm0, xmm1, xmm1
    inc rax
    cmp rax, r8
    jb 3b
4:
    vzeroupper
    ret

    .p2align 4
    .globl prism_ga_dist_sq_avx2
prism_ga_dist_sq_avx2:
    # Win64: rcx = a, rdx = b, r8 = n
    vxorpd ymm0, ymm0, ymm0
    xor rax, rax
    mov r9, r8
    and r9, -4
    jz 2f
1:
    vmovupd ymm1, [rcx + rax*8]
    vsubpd ymm1, ymm1, [rdx + rax*8]
    vfmadd231pd ymm0, ymm1, ymm1
    add rax, 4
    cmp rax, r9
    jb 1b
    vextractf128 xmm1, ymm0, 1
    vaddpd xmm0, xmm0, xmm1
    vhaddpd xmm0, xmm0, xmm0
2:
    cmp rax, r8
    jae 4f
3:
    vmovsd xmm1, [rcx + rax*8]
    vsubsd xmm1, xmm1, [rdx + rax*8]
    vfmadd231sd xmm0, xmm1, xmm1
    inc rax
    cmp rax, r8
    jb 3b
4:
    vzeroupper
    ret

    .p2align 4
    .globl prism_ga_l1_dist_avx2
prism_ga_l1_dist_avx2:
    # Win64: rcx = a, rdx = b, r8 = n; abs-mask = 0x7FFFFFFFFFFFFFFF in ymm3
    vxorpd ymm0, ymm0, ymm0
    mov rax, 0x7FFFFFFFFFFFFFFF
    vmovq xmm3, rax
    vbroadcastsd ymm3, xmm3
    xor rax, rax
    mov r9, r8
    and r9, -4
    jz 2f
1:
    vmovupd ymm1, [rcx + rax*8]
    vsubpd ymm1, ymm1, [rdx + rax*8]
    vandpd ymm1, ymm1, ymm3
    vaddpd ymm0, ymm0, ymm1
    add rax, 4
    cmp rax, r9
    jb 1b
    vextractf128 xmm1, ymm0, 1
    vaddpd xmm0, xmm0, xmm1
    vhaddpd xmm0, xmm0, xmm0
2:
    cmp rax, r8
    jae 4f
3:
    vmovsd xmm1, [rcx + rax*8]
    vsubsd xmm1, xmm1, [rdx + rax*8]
    vandpd xmm1, xmm1, xmm3
    vaddsd xmm0, xmm0, xmm1
    inc rax
    cmp rax, r8
    jb 3b
4:
    vzeroupper
    ret

    .p2align 4
    .globl prism_ga_dist_mat_avx512_4x
prism_ga_dist_mat_avx512_4x:
    # Win64: rcx = a_row, rdx = b_mat, r8 = nb (mult of 4), r9 = d (mult of 8), [rsp+40] = out
    # Zero push/pop & zero imul inside inner loop! Pure dual-pipe AVX-512F FMA streaming!
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov r10, [rsp + 80]      # out ptr (40 + 40 for 5 pushes)
    mov r14, r9
    shl r14, 3               # stride = d * 8 bytes
    lea r15, [r14 * 4]       # stride4 = 4 * d * 8 bytes
    mov rbx, rdx             # cur_b = &b_mat[0]
    xor r11, r11             # j = 0
1:
    lea r12, [rbx + r14]     # b[j+1]
    lea r13, [r12 + r14]     # b[j+2]
    lea rdx, [r13 + r14]     # b[j+3]
    vxorpd zmm0, zmm0, zmm0
    vxorpd zmm1, zmm1, zmm1
    vxorpd zmm2, zmm2, zmm2
    vxorpd zmm3, zmm3, zmm3
    xor rax, rax             # k_bytes = 0
2:
    vmovupd zmm4, [rcx + rax]
    vsubpd zmm5, zmm4, [rbx + rax]
    vfmadd231pd zmm0, zmm5, zmm5
    vsubpd zmm5, zmm4, [r12 + rax]
    vfmadd231pd zmm1, zmm5, zmm5
    vsubpd zmm5, zmm4, [r13 + rax]
    vfmadd231pd zmm2, zmm5, zmm5
    vsubpd zmm5, zmm4, [rdx + rax]
    vfmadd231pd zmm3, zmm5, zmm5
    add rax, 64
    cmp rax, r14
    jb 2b

    # Horizontal fold zmm0..zmm3 -> xmm0..xmm3 and store 4 f64 results!
    vextractf64x4 ymm4, zmm0, 1
    vaddpd ymm0, ymm0, ymm4
    vextractf128 xmm4, ymm0, 1
    vaddpd xmm0, xmm0, xmm4
    vhaddpd xmm0, xmm0, xmm0
    vmovsd [r10 + r11*8], xmm0

    vextractf64x4 ymm4, zmm1, 1
    vaddpd ymm1, ymm1, ymm4
    vextractf128 xmm4, ymm1, 1
    vaddpd xmm1, xmm1, xmm4
    vhaddpd xmm1, xmm1, xmm1
    vmovsd [r10 + r11*8 + 8], xmm1

    vextractf64x4 ymm4, zmm2, 1
    vaddpd ymm2, ymm2, ymm4
    vextractf128 xmm4, ymm2, 1
    vaddpd xmm2, xmm2, xmm4
    vhaddpd xmm2, xmm2, xmm2
    vmovsd [r10 + r11*8 + 16], xmm2

    vextractf64x4 ymm4, zmm3, 1
    vaddpd ymm3, ymm3, ymm4
    vextractf128 xmm4, ymm3, 1
    vaddpd xmm3, xmm3, xmm4
    vhaddpd xmm3, xmm3, xmm3
    vmovsd [r10 + r11*8 + 24], xmm3

    add rbx, r15             # advance cur_b by 4 rows
    add r11, 4
    cmp r11, r8
    jb 1b

    vzeroupper
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

    .p2align 4
    .globl prism_ga_pearson_stats_avx2
prism_ga_pearson_stats_avx2:
    # Win64: rcx = a, rdx = b, r8 = n, r9 = out[5] (sx, sy, sxx, syy, sxy)
    # Save Win64 callee-saved xmm6, xmm7 on stack!
    sub rsp, 40
    vmovdqu [rsp], xmm6
    vmovdqu [rsp + 16], xmm7

    vxorpd ymm0, ymm0, ymm0   # sx
    vxorpd ymm1, ymm1, ymm1   # sy
    vxorpd ymm2, ymm2, ymm2   # sxx
    vxorpd ymm3, ymm3, ymm3   # syy
    vxorpd ymm4, ymm4, ymm4   # sxy

    xor rax, rax
    mov r10, r8
    and r10, -4
    jz 2f
1:
    vmovupd ymm5, [rcx + rax*8]
    vmovupd ymm6, [rdx + rax*8]
    vaddpd ymm0, ymm0, ymm5
    vaddpd ymm1, ymm1, ymm6
    vfmadd231pd ymm2, ymm5, ymm5
    vfmadd231pd ymm3, ymm6, ymm6
    vfmadd231pd ymm4, ymm5, ymm6
    add rax, 4
    cmp rax, r10
    jb 1b

    # Horizontal fold all 5 accumulators -> xmm0..xmm4
    vextractf128 xmm7, ymm0, 1
    vaddpd xmm0, xmm0, xmm7
    vhaddpd xmm0, xmm0, xmm0

    vextractf128 xmm7, ymm1, 1
    vaddpd xmm1, xmm1, xmm7
    vhaddpd xmm1, xmm1, xmm1

    vextractf128 xmm7, ymm2, 1
    vaddpd xmm2, xmm2, xmm7
    vhaddpd xmm2, xmm2, xmm2

    vextractf128 xmm7, ymm3, 1
    vaddpd xmm3, xmm3, xmm7
    vhaddpd xmm3, xmm3, xmm3

    vextractf128 xmm7, ymm4, 1
    vaddpd xmm4, xmm4, xmm7
    vhaddpd xmm4, xmm4, xmm4
2:
    cmp rax, r8
    jae 4f
3:
    vmovsd xmm5, [rcx + rax*8]
    vmovsd xmm6, [rdx + rax*8]
    vaddsd xmm0, xmm0, xmm5
    vaddsd xmm1, xmm1, xmm6
    vfmadd231sd xmm2, xmm5, xmm5
    vfmadd231sd xmm3, xmm6, xmm6
    vfmadd231sd xmm4, xmm5, xmm6
    inc rax
    cmp rax, r8
    jb 3b
4:
    vmovsd [r9], xmm0
    vmovsd [r9 + 8], xmm1
    vmovsd [r9 + 16], xmm2
    vmovsd [r9 + 24], xmm3
    vmovsd [r9 + 32], xmm4

    vmovdqu xmm6, [rsp]
    vmovdqu xmm7, [rsp + 16]
    add rsp, 40
    vzeroupper
    ret
"#
);

// ============================================================================
// Hand-Written x86-64 Assembly (SysV AMD64 ABI for Linux & macOS: rdi, rsi, rdx, rcx)
// ============================================================================
#[cfg(all(target_arch = "x86_64", unix))]
core::arch::global_asm!(
    r#"
    .text
    .p2align 4
    .globl prism_ga_dist_sq_avx512
prism_ga_dist_sq_avx512:
    vxorpd zmm0, zmm0, zmm0
    xor rax, rax
    mov r9, rdx
    and r9, -8
    jz 2f
1:
    vmovupd zmm1, [rdi + rax*8]
    vsubpd zmm1, zmm1, [rsi + rax*8]
    vfmadd231pd zmm0, zmm1, zmm1
    add rax, 8
    cmp rax, r9
    jb 1b
    vextractf64x4 ymm1, zmm0, 1
    vaddpd ymm0, ymm0, ymm1
    vextractf128 xmm1, ymm0, 1
    vaddpd xmm0, xmm0, xmm1
    vhaddpd xmm0, xmm0, xmm0
2:
    cmp rax, rdx
    jae 4f
3:
    vmovsd xmm1, [rdi + rax*8]
    vsubsd xmm1, xmm1, [rsi + rax*8]
    vfmadd231sd xmm0, xmm1, xmm1
    inc rax
    cmp rax, rdx
    jb 3b
4:
    vzeroupper
    ret

    .p2align 4
    .globl prism_ga_dist_sq_avx2
prism_ga_dist_sq_avx2:
    vxorpd ymm0, ymm0, ymm0
    xor rax, rax
    mov r9, rdx
    and r9, -4
    jz 2f
1:
    vmovupd ymm1, [rdi + rax*8]
    vsubpd ymm1, ymm1, [rsi + rax*8]
    vfmadd231pd ymm0, ymm1, ymm1
    add rax, 4
    cmp rax, r9
    jb 1b
    vextractf128 xmm1, ymm0, 1
    vaddpd xmm0, xmm0, xmm1
    vhaddpd xmm0, xmm0, xmm0
2:
    cmp rax, rdx
    jae 4f
3:
    vmovsd xmm1, [rdi + rax*8]
    vsubsd xmm1, xmm1, [rsi + rax*8]
    vfmadd231sd xmm0, xmm1, xmm1
    inc rax
    cmp rax, rdx
    jb 3b
4:
    vzeroupper
    ret

    .p2align 4
    .globl prism_ga_l1_dist_avx2
prism_ga_l1_dist_avx2:
    vxorpd ymm0, ymm0, ymm0
    mov rax, 0x7FFFFFFFFFFFFFFF
    vmovq xmm3, rax
    vbroadcastsd ymm3, xmm3
    xor rax, rax
    mov r9, rdx
    and r9, -4
    jz 2f
1:
    vmovupd ymm1, [rdi + rax*8]
    vsubpd ymm1, ymm1, [rsi + rax*8]
    vandpd ymm1, ymm1, ymm3
    vaddpd ymm0, ymm0, ymm1
    add rax, 4
    cmp rax, r9
    jb 1b
    vextractf128 xmm1, ymm0, 1
    vaddpd xmm0, xmm0, xmm1
    vhaddpd xmm0, xmm0, xmm0
2:
    cmp rax, rdx
    jae 4f
3:
    vmovsd xmm1, [rdi + rax*8]
    vsubsd xmm1, xmm1, [rsi + rax*8]
    vandpd xmm1, xmm1, xmm3
    vaddsd xmm0, xmm0, xmm1
    inc rax
    cmp rax, rdx
    jb 3b
4:
    vzeroupper
    ret

    .p2align 4
    .globl prism_ga_dist_mat_avx512_4x
prism_ga_dist_mat_avx512_4x:
    # SysV AMD64 (Linux/macOS): rdi = a_row, rsi = b_mat, rdx = nb, rcx = d, r8 = out
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov r14, rcx
    shl r14, 3               # stride = d * 8 bytes
    lea r15, [r14 * 4]       # stride4 = 4 * d * 8 bytes
    mov rbx, rsi             # cur_b = &b_mat[0]
    xor r11, r11             # j = 0
1:
    lea r12, [rbx + r14]     # b[j+1]
    lea r13, [r12 + r14]     # b[j+2]
    lea r9,  [r13 + r14]     # b[j+3]
    vxorpd zmm0, zmm0, zmm0
    vxorpd zmm1, zmm1, zmm1
    vxorpd zmm2, zmm2, zmm2
    vxorpd zmm3, zmm3, zmm3
    xor rax, rax
2:
    vmovupd zmm4, [rdi + rax]
    vsubpd zmm5, zmm4, [rbx + rax]
    vfmadd231pd zmm0, zmm5, zmm5
    vsubpd zmm5, zmm4, [r12 + rax]
    vfmadd231pd zmm1, zmm5, zmm5
    vsubpd zmm5, zmm4, [r13 + rax]
    vfmadd231pd zmm2, zmm5, zmm5
    vsubpd zmm5, zmm4, [r9 + rax]
    vfmadd231pd zmm3, zmm5, zmm5
    add rax, 64
    cmp rax, r14
    jb 2b
    vextractf64x4 ymm4, zmm0, 1
    vaddpd ymm0, ymm0, ymm4
    vextractf128 xmm4, ymm0, 1
    vaddpd xmm0, xmm0, xmm4
    vhaddpd xmm0, xmm0, xmm0
    vmovsd [r8 + r11*8], xmm0
    vextractf64x4 ymm4, zmm1, 1
    vaddpd ymm1, ymm1, ymm4
    vextractf128 xmm4, ymm1, 1
    vaddpd xmm1, xmm1, xmm4
    vhaddpd xmm1, xmm1, xmm1
    vmovsd [r8 + r11*8 + 8], xmm1
    vextractf64x4 ymm4, zmm2, 1
    vaddpd ymm2, ymm2, ymm4
    vextractf128 xmm4, ymm2, 1
    vaddpd xmm2, xmm2, xmm4
    vhaddpd xmm2, xmm2, xmm2
    vmovsd [r8 + r11*8 + 16], xmm2
    vextractf64x4 ymm4, zmm3, 1
    vaddpd ymm3, ymm3, ymm4
    vextractf128 xmm4, ymm3, 1
    vaddpd xmm3, xmm3, xmm4
    vhaddpd xmm3, xmm3, xmm3
    vmovsd [r8 + r11*8 + 24], xmm3
    add rbx, r15
    add r11, 4
    cmp r11, rdx
    jb 1b
    vzeroupper
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    ret

    .p2align 4
    .globl prism_ga_pearson_stats_avx2
prism_ga_pearson_stats_avx2:
    vxorpd ymm0, ymm0, ymm0
    vxorpd ymm1, ymm1, ymm1
    vxorpd ymm2, ymm2, ymm2
    vxorpd ymm3, ymm3, ymm3
    vxorpd ymm4, ymm4, ymm4
    xor rax, rax
    mov r10, rdx
    and r10, -4
    jz 2f
1:
    vmovupd ymm5, [rdi + rax*8]
    vmovupd ymm6, [rsi + rax*8]
    vaddpd ymm0, ymm0, ymm5
    vaddpd ymm1, ymm1, ymm6
    vfmadd231pd ymm2, ymm5, ymm5
    vfmadd231pd ymm3, ymm6, ymm6
    vfmadd231pd ymm4, ymm5, ymm6
    add rax, 4
    cmp rax, r10
    jb 1b
    vextractf128 xmm7, ymm0, 1
    vaddpd xmm0, xmm0, xmm7
    vhaddpd xmm0, xmm0, xmm0
    vextractf128 xmm7, ymm1, 1
    vaddpd xmm1, xmm1, xmm7
    vhaddpd xmm1, xmm1, xmm1
    vextractf128 xmm7, ymm2, 1
    vaddpd xmm2, xmm2, xmm7
    vhaddpd xmm2, xmm2, xmm2
    vextractf128 xmm7, ymm3, 1
    vaddpd xmm3, xmm3, xmm7
    vhaddpd xmm3, xmm3, xmm3
    vextractf128 xmm7, ymm4, 1
    vaddpd xmm4, xmm4, xmm7
    vhaddpd xmm4, xmm4, xmm4
2:
    cmp rax, rdx
    jae 4f
3:
    vmovsd xmm5, [rdi + rax*8]
    vmovsd xmm6, [rsi + rax*8]
    vaddsd xmm0, xmm0, xmm5
    vaddsd xmm1, xmm1, xmm6
    vfmadd231sd xmm2, xmm5, xmm5
    vfmadd231sd xmm3, xmm6, xmm6
    vfmadd231sd xmm4, xmm5, xmm6
    inc rax
    cmp rax, rdx
    jb 3b
4:
    vmovsd [rcx], xmm0
    vmovsd [rcx + 8], xmm1
    vmovsd [rcx + 16], xmm2
    vmovsd [rcx + 24], xmm3
    vmovsd [rcx + 32], xmm4
    vzeroupper
    ret
"#
);

#[cfg(target_arch = "x86_64")]
unsafe extern "C" {
    fn prism_ga_dist_sq_avx512(a: *const f64, b: *const f64, n: usize) -> f64;
    fn prism_ga_dist_sq_avx2(a: *const f64, b: *const f64, n: usize) -> f64;
    fn prism_ga_l1_dist_avx2(a: *const f64, b: *const f64, n: usize) -> f64;
    fn prism_ga_pearson_stats_avx2(a: *const f64, b: *const f64, n: usize, out: *mut f64);
    fn prism_ga_dist_mat_avx512_4x(a_row: *const f64, b_mat: *const f64, nb: usize, d: usize, out: *mut f64);
}

/// 4-way unrolled batched AVX-512F row-vs-matrix distance kernel (cached CPUID dispatch, zero inner check!).
pub fn dist_row_vs_mat_avx512(a_row: &[f64], b_mat: &[f64], nb: usize, d: usize, out: &mut [f64]) {
    #[cfg(target_arch = "x86_64")]
    {
        if d > 0 && d % 8 == 0 && nb >= 4 && detected_simd_tier() == SimdTier::Avx512F {
            let nb4 = nb & !3;
            unsafe {
                prism_ga_dist_mat_avx512_4x(a_row.as_ptr(), b_mat.as_ptr(), nb4, d, out.as_mut_ptr());
            }
            for j in nb4..nb {
                out[j] = dist_sq_asm_avx512(a_row, &b_mat[j * d..(j + 1) * d]);
            }
            return;
        }
    }
    for j in 0..nb {
        out[j] = dist_sq_asm_avx512(a_row, &b_mat[j * d..(j + 1) * d]);
    }
}

#[inline(never)]
pub fn dist_sq_scalar(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    let mut acc = 0.0_f64;
    for i in 0..n {
        let d = a[i] - b[i];
        acc += d * d;
    }
    acc
}

#[inline]
pub fn dist_sq_asm_avx512(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if detected_simd_tier() == SimdTier::Avx512F {
            return unsafe { prism_ga_dist_sq_avx512(a.as_ptr(), b.as_ptr(), n) };
        }
    }
    dist_sq_scalar(a, b)
}

#[inline]
pub fn dist_sq_asm_avx2(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if matches!(detected_simd_tier(), SimdTier::Avx512F | SimdTier::Avx2Fma) {
            return unsafe { prism_ga_dist_sq_avx2(a.as_ptr(), b.as_ptr(), n) };
        }
    }
    dist_sq_scalar(a, b)
}

#[inline]
pub fn dist_sq_auto(a: &[f64], b: &[f64]) -> f64 {
    // Avoid vzeroupper FFI overhead on tiny vectors (d < 8)!
    if a.len().min(b.len()) < 8 {
        return dist_sq_scalar(a, b);
    }
    match detected_simd_tier() {
        SimdTier::Avx512F => dist_sq_asm_avx512(a, b),
        SimdTier::Avx2Fma => dist_sq_asm_avx2(a, b),
        SimdTier::PortableScalar => dist_sq_scalar(a, b),
    }
}

#[inline]
pub fn l1_dist_scalar(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    let mut acc = 0.0_f64;
    for i in 0..n {
        acc += (a[i] - b[i]).abs();
    }
    acc
}

#[inline]
pub fn l1_dist_asm(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if matches!(detected_simd_tier(), SimdTier::Avx512F | SimdTier::Avx2Fma) {
            return unsafe { prism_ga_l1_dist_avx2(a.as_ptr(), b.as_ptr(), n) };
        }
    }
    l1_dist_scalar(a, b)
}

#[inline]
pub fn pearson_scalar(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let nf = n as f64;
    let ma = a[..n].iter().sum::<f64>() / nf;
    let mb = b[..n].iter().sum::<f64>() / nf;
    let mut va = 0.0_f64;
    let mut vb = 0.0_f64;
    let mut cov = 0.0_f64;
    for i in 0..n {
        let da = a[i] - ma;
        let db = b[i] - mb;
        va += da * da;
        vb += db * db;
        cov += da * db;
    }
    let sda = if va > 0.0 { va.sqrt() } else { 1.0 };
    let sdb = if vb > 0.0 { vb.sqrt() } else { 1.0 };
    cov / (sda * sdb)
}

#[inline]
pub fn pearson_asm(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if matches!(detected_simd_tier(), SimdTier::Avx512F | SimdTier::Avx2Fma) {
            let mut st = [0.0_f64; 5];
            unsafe {
                prism_ga_pearson_stats_avx2(a.as_ptr(), b.as_ptr(), n, st.as_mut_ptr());
            }
            let nf = n as f64;
            let [sx, sy, sxx, syy, sxy] = st;
            let num = sxy - (sx * sy) / nf;
            let vx = (sxx - (sx * sx) / nf).max(0.0);
            let vy = (syy - (sy * sy) / nf).max(0.0);
            let sdx = if vx > 1e-24 { vx.sqrt() } else { 1.0 };
            let sdy = if vy > 1e-24 { vy.sqrt() } else { 1.0 };
            let r = num / (sdx * sdy);
            if r.is_finite() {
                return r.clamp(-1.0, 1.0);
            }
        }
    }
    pearson_scalar(a, b)
}

/// Pairwise N x M squared-Euclidean distance matrix using selected tier.
pub fn pairwise_dist_matrix(a_flat: &[f64], na: usize, b_flat: &[f64], nb: usize, d: usize, use_asm: bool) -> Vec<f64> {
    let mut out = vec![0.0_f64; na * nb];
    for i in 0..na {
        let ra = &a_flat[i * d..(i + 1) * d];
        for j in 0..nb {
            let rb = &b_flat[j * d..(j + 1) * d];
            out[i * nb + j] = if use_asm {
                dist_sq_auto(ra, rb)
            } else {
                dist_sq_scalar(ra, rb)
            };
        }
    }
    out
}
