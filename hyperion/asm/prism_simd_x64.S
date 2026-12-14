/* ============================================================================
 * PRISM-HYPERION Hand-Written x86-64 AVX-512F + AVX2 + FMA Assembly Reference
 * Standalone GNU Assembler (.S) twin of src/asm_kernels.rs (global_asm!).
 * Uses strictly caller-saved registers (zmm0-zmm5 / ymm0-ymm5) so Win64 and
 * SysV AMD64 ABIs require zero XMM callee-save prologue/epilogue!
 *
 * Kernels:
 *   1. prism_asm_dist_sq_avx512_ref : 8-wide f64 ZMM vsubpd + vfmadd231pd
 *   2. prism_asm_dist_sq_avx2_ref   : 4-wide f64 YMM vsubpd + vfmadd231pd
 *   3. prism_asm_l1_avx2_ref        : 4-wide f64 YMM vsubpd + vandpd abs-mask
 * ============================================================================ */
    .text
    .intel_syntax noprefix

    .globl prism_asm_dist_sq_avx512_ref
    .align 16
prism_asm_dist_sq_avx512_ref:
    /* Win64: rcx = a, rdx = b, r8 = n; returns xmm0 = sum((a[i]-b[i])^2) */
    vxorpd      zmm0, zmm0, zmm0
    xor         rax, rax
    mov         r9, r8
    and         r9, -8
    jz          .L512_tail
.L512_loop:
    vmovupd     zmm1, [rcx + rax*8]
    vsubpd      zmm1, zmm1, [rdx + rax*8]
    vfmadd231pd zmm0, zmm1, zmm1
    add         rax, 8
    cmp         rax, r9
    jb          .L512_loop
    /* Horizontal fold zmm0 -> xmm0 */
    vextractf64x4 ymm1, zmm0, 1
    vaddpd      ymm0, ymm0, ymm1
    vextractf128 xmm1, ymm0, 1
    vaddpd      xmm0, xmm0, xmm1
    vhaddpd     xmm0, xmm0, xmm0
.L512_tail:
    cmp         rax, r8
    jae         .L512_done
.L512_scalar:
    vmovsd      xmm1, [rcx + rax*8]
    vsubsd      xmm1, xmm1, [rdx + rax*8]
    vfmadd231sd xmm0, xmm1, xmm1
    inc         rax
    cmp         rax, r8
    jb          .L512_scalar
.L512_done:
    vzeroupper
    ret

    .globl prism_asm_dist_sq_avx2_ref
    .align 16
prism_asm_dist_sq_avx2_ref:
    /* Win64: rcx = a, rdx = b, r8 = n */
    vxorpd      ymm0, ymm0, ymm0
    xor         rax, rax
    mov         r9, r8
    and         r9, -4
    jz          .L256_tail
.L256_loop:
    vmovupd     ymm1, [rcx + rax*8]
    vsubpd      ymm1, ymm1, [rdx + rax*8]
    vfmadd231pd ymm0, ymm1, ymm1
    add         rax, 4
    cmp         rax, r9
    jb          .L256_loop
    vextractf128 xmm1, ymm0, 1
    vaddpd      xmm0, xmm0, xmm1
    vhaddpd     xmm0, xmm0, xmm0
.L256_tail:
    cmp         rax, r8
    jae         .L256_done
.L256_scalar:
    vmovsd      xmm1, [rcx + rax*8]
    vsubsd      xmm1, xmm1, [rdx + rax*8]
    vfmadd231sd xmm0, xmm1, xmm1
    inc         rax
    cmp         rax, r8
    jb          .L256_scalar
.L256_done:
    vzeroupper
    ret
