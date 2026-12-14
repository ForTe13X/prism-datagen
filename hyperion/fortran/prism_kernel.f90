! ============================================================================
! PRISM-HYPERION Fortran 2018 Scientific Numerical Kernel (ISO_C_BINDING)
! Compiled natively with GCC 16.2 gfortran (-O3 -march=native -funroll-loops)
!
! Exports 5 C-ABI pure numerical kernels for zero-aliasing SIMD performance:
!   1. prism_f90_simulate_policy   : Vectorized closed-loop CRN ensemble rollout
!   2. prism_f90_bh_fdr_fisher     : Exact Fisher chi2_{2k} + Benjamini-Hochberg FDR
!   3. prism_f90_roc_auc           : Exact tie-aware Mann-Whitney U ROC-AUC
!   4. prism_f90_zscore_rank_mb    : 2-channel affine z-score + rank + mutual-best
!   5. prism_f90_galaxy_relax      : Deterministic Fruchterman-Reingold layout step
! ============================================================================
module prism_fortran_kernel
  use, intrinsic :: iso_c_binding
  implicit none
  private

  public :: prism_f90_version
  public :: prism_f90_simulate_policy
  public :: prism_f90_bh_fdr_fisher
  public :: prism_f90_roc_auc
  public :: prism_f90_zscore_rank_mb
  public :: prism_f90_galaxy_relax

contains

  integer(c_int) function prism_f90_version() bind(C, name="prism_f90_version")
    prism_f90_version = 20260203_c_int
  end function prism_f90_version

  ! --------------------------------------------------------------------------
  ! 1. Vectorized Column-Major Closed-Loop Sequential Policy Ensemble Rollout
  !    Outer loop: horizon f = 1..horizon; Inner contiguous loop: rolls k = 1..n_rolls!
  !    shocks(n_rolls, horizon) is column-major (stride-1 in k), enabling GCC 16.2
  !    auto-vectorization across 8 Monte Carlo rolls per AVX-512F vector instruction!
  ! --------------------------------------------------------------------------
  subroutine prism_f90_simulate_policy( &
      n_rolls, horizon, n_rules, baseline, rate, trend, vol, lo_bound, hi_bound, &
      has_limit, limit_val, rule_ops, rule_vals, rule_acts, rule_bys, shocks, &
      out_lo, out_mid, out_hi, out_breach_frame, out_breach_rate, &
      out_terminal_mid, out_worst_terminal) bind(C, name="prism_f90_simulate_policy")
    integer(c_int), intent(in), value :: n_rolls, horizon, n_rules, has_limit
    real(c_double), intent(in), value :: baseline, rate, trend, vol, lo_bound, hi_bound, limit_val
    integer(c_int), intent(in) :: rule_ops(max(1, n_rules)), rule_acts(max(1, n_rules))
    real(c_double), intent(in) :: rule_vals(max(1, n_rules)), rule_bys(max(1, n_rules))
    real(c_double), intent(in) :: shocks(max(1, n_rolls * horizon))
    real(c_double), intent(out) :: out_lo(horizon + 1), out_mid(horizon + 1), out_hi(horizon + 1)
    integer(c_int), intent(out) :: out_breach_frame
    real(c_double), intent(out) :: out_breach_rate, out_terminal_mid, out_worst_terminal

    real(c_double), allocatable :: x(:), offset(:), pulse(:), col(:)
    integer, allocatable :: fired(:,:), roll_breached(:)
    real(c_double) :: span, b_round, rv, rby_span, xk, cmin, cmax, m1, m2
    integer :: k, f, r, rop, ract, breached_rolls, mid_idx, base_off

    span = hi_bound - lo_bound
    if (abs(span) < 1.0d-15) span = 1.0d0

    allocate(x(n_rolls), offset(n_rolls), pulse(n_rolls), col(n_rolls))
    allocate(fired(n_rolls, max(1, n_rules)), roll_breached(n_rolls))

    b_round = nint(baseline * 1000.0d0) / 1000.0d0
    x = baseline
    col = b_round
    fired = 0
    if (has_limit /= 0 .and. b_round >= limit_val) then
      roll_breached = 1
    else
      roll_breached = 0
    end if

    out_lo(1) = b_round
    out_mid(1) = b_round
    out_hi(1) = b_round
    out_breach_frame = -1
    if (has_limit /= 0 .and. b_round >= limit_val) out_breach_frame = 0

    do f = 1, horizon
      offset = 0.0d0
      pulse = 0.0d0

      ! Evaluate all rules vector-friendly across contiguous rolls k = 1..n_rolls
      do r = 1, n_rules
        rop = rule_ops(r)
        ract = rule_acts(r)
        rv = rule_vals(r)
        rby_span = rule_bys(r) * span
        if (rop == 0) then
          do k = 1, n_rolls
            if (fired(k, r) == 0 .and. x(k) >= rv) fired(k, r) = f
          end do
        else if (rop == 1) then
          do k = 1, n_rolls
            if (fired(k, r) == 0 .and. x(k) <= rv) fired(k, r) = f
          end do
        else if (rop == 2) then
          do k = 1, n_rolls
            if (fired(k, r) == 0 .and. x(k) > rv) fired(k, r) = f
          end do
        else if (rop == 3) then
          do k = 1, n_rolls
            if (fired(k, r) == 0 .and. x(k) < rv) fired(k, r) = f
          end do
        end if

        if (ract == 0) then
          do k = 1, n_rolls
            if (fired(k, r) > 0) offset(k) = offset(k) + rby_span
          end do
        else if (ract == 1) then
          do k = 1, n_rolls
            if (fired(k, r) == f) pulse(k) = pulse(k) + rby_span
          end do
        end if
      end do

      ! Contiguous SIMD update + O(N) min/max using hardware vrndscalepd (anint!) across 8 rolls/cycle!
      base_off = (f - 1) * n_rolls
      cmin = hi_bound
      cmax = lo_bound
      do k = 1, n_rolls
        xk = x(k) + rate * ((baseline + offset(k)) - x(k)) + trend + vol * shocks(base_off + k)
        xk = xk + pulse(k)
        if (xk > hi_bound) xk = hi_bound
        if (xk < lo_bound) xk = lo_bound
        x(k) = xk
        col(k) = anint(xk * 1000.0d0) / 1000.0d0
        if (col(k) < cmin) cmin = col(k)
        if (col(k) > cmax) cmax = col(k)
        if (has_limit /= 0 .and. col(k) >= limit_val) roll_breached(k) = 1
      end do

      out_lo(f + 1) = cmin
      out_hi(f + 1) = cmax
      ! Single O(N) Quickselect + vectorized minval for upper median (50% less work!)
      if (mod(n_rolls, 2) == 1) then
        out_mid(f + 1) = select_kth(col, n_rolls, (n_rolls + 1) / 2)
      else
        mid_idx = n_rolls / 2
        m1 = select_kth(col, n_rolls, mid_idx)
        m2 = minval(col(mid_idx + 1 : n_rolls))
        out_mid(f + 1) = 0.5d0 * (m1 + m2)
      end if
      out_mid(f + 1) = anint(out_mid(f + 1) * 1000.0d0) / 1000.0d0
      if (out_breach_frame == -1 .and. has_limit /= 0 .and. out_mid(f + 1) >= limit_val) then
        out_breach_frame = f
      end if
    end do

    out_terminal_mid = out_mid(horizon + 1)
    out_worst_terminal = out_hi(horizon + 1)
    breached_rolls = sum(roll_breached)
    if (has_limit /= 0 .and. n_rolls > 0) then
      out_breach_rate = real(breached_rolls, c_double) / real(n_rolls, c_double)
    else
      out_breach_rate = 0.0d0
    end if

    deallocate(x, offset, pulse, col, fired, roll_breached)
  end subroutine prism_f90_simulate_policy

  ! --------------------------------------------------------------------------
  ! 2. Exact Fisher chi^2_{6} Combiner + Benjamini-Hochberg Step-Up FDR
  !    Given per-bridge scores (sh, fp, rl) and sorted permutation null pools
  !    (nsh, nfp, nrl), computes right-tail ECDF p-values, exact Fisher p_comb,
  !    and BH rejection flags at target q.
  ! --------------------------------------------------------------------------
  subroutine prism_f90_bh_fdr_fisher( &
      m, n_null, q, sh, fp, rl, nsh, nfp, nrl, out_pcomb, out_reject) &
      bind(C, name="prism_f90_bh_fdr_fisher")
    integer(c_int), intent(in), value :: m, n_null
    real(c_double), intent(in), value :: q
    real(c_double), intent(in) :: sh(max(1, m)), fp(max(1, m)), rl(max(1, m))
    real(c_double), intent(in) :: nsh(max(1, n_null)), nfp(max(1, n_null)), nrl(max(1, n_null))
    real(c_double), intent(out) :: out_pcomb(max(1, m))
    integer(c_int), intent(out) :: out_reject(max(1, m))

    real(c_double), parameter :: TINY_P = 1.0d-12
    real(c_double) :: p1, p2, p3, x, half, p_comb
    integer, allocatable :: order(:)
    integer :: i, kmax, rank_i

    if (m <= 0) return

    allocate(order(m))
    do i = 1, m
      p1 = right_tail_p(sh(i), nsh, n_null)
      p2 = right_tail_p(fp(i), nfp, n_null)
      p3 = right_tail_p(rl(i), nrl, n_null)
      x = -2.0d0 * (log(max(p1, TINY_P)) + log(max(p2, TINY_P)) + log(max(p3, TINY_P)))
      half = 0.5d0 * x
      p_comb = exp(-half) * (1.0d0 + half + 0.5d0 * half * half)
      if (p_comb > 1.0d0) p_comb = 1.0d0
      out_pcomb(i) = p_comb
      order(i) = i
      out_reject(i) = 0
    end do

    call argsort_doubles(out_pcomb, order, m)

    kmax = 0
    do rank_i = 1, m
      if (out_pcomb(order(rank_i)) <= (real(rank_i, c_double) / real(m, c_double)) * q) then
        kmax = rank_i
      end if
    end do

    do rank_i = 1, kmax
      out_reject(order(rank_i)) = 1
    end do

    deallocate(order)
  end subroutine prism_f90_bh_fdr_fisher

  ! --------------------------------------------------------------------------
  ! 3. Exact Tie-Aware Mann-Whitney U ROC-AUC (matches nexus_eval.roc_auc)
  ! --------------------------------------------------------------------------
  real(c_double) function prism_f90_roc_auc(n, scores, labels) bind(C, name="prism_f90_roc_auc")
    integer(c_int), intent(in), value :: n
    real(c_double), intent(in) :: scores(max(1, n))
    integer(c_int), intent(in) :: labels(max(1, n))

    integer, allocatable :: order(:)
    real(c_double), allocatable :: ranks(:)
    integer :: i, j, k, pos, neg
    real(c_double) :: avg_r, rank_sum_pos

    if (n <= 1) then
      prism_f90_roc_auc = 0.5d0
      return
    end if

    pos = 0
    do i = 1, n
      if (labels(i) == 1) pos = pos + 1
    end do
    neg = n - pos
    if (pos == 0 .or. neg == 0) then
      prism_f90_roc_auc = 0.5d0
      return
    end if

    allocate(order(n), ranks(n))
    do i = 1, n
      order(i) = i
    end do
    call argsort_doubles(scores, order, n)

    i = 1
    do while (i <= n)
      j = i
      do while (j < n)
        if (.not. (scores(order(j + 1)) > scores(order(i))) .and. &
            .not. (scores(order(j + 1)) < scores(order(i)))) then
          j = j + 1
        else
          exit
        end if
      end do
      avg_r = 0.5d0 * real(i + j, c_double)
      do k = i, j
        ranks(order(k)) = avg_r
      end do
      i = j + 1
    end do

    rank_sum_pos = 0.0d0
    do i = 1, n
      if (labels(i) == 1) rank_sum_pos = rank_sum_pos + ranks(i)
    end do

    prism_f90_roc_auc = (rank_sum_pos - real(pos, c_double) * real(pos + 1, c_double) * 0.5d0) &
                        / (real(pos, c_double) * real(neg, c_double))
    deallocate(order, ranks)
  end function prism_f90_roc_auc

  ! --------------------------------------------------------------------------
  ! 4. 2-Channel Split Affine Z-Score / Monotone Rank + Mutual-Best Distance Matrix
  !    mode = 0 -> per-column z-score; mode = 1 -> per-column percentile rank
  !    Input mats are row-major flattened from Rust: A(na * d), B(nb * d).
  !    Outputs out_dist(na * nb) row-major, best_b(na) (0-based), best_a(nb) (0-based).
  ! --------------------------------------------------------------------------
  subroutine prism_f90_zscore_rank_mb(na, nb, d, mode, mat_a, mat_b, out_dist, best_b, best_a) &
      bind(C, name="prism_f90_zscore_rank_mb")
    integer(c_int), intent(in), value :: na, nb, d, mode
    real(c_double), intent(in) :: mat_a(max(1, na * d)), mat_b(max(1, nb * d))
    real(c_double), intent(out) :: out_dist(max(1, na * nb))
    integer(c_int), intent(out) :: best_b(max(1, na)), best_a(max(1, nb))

    real(c_double), allocatable :: va(:,:), vb(:,:)
    integer :: i, j, k, best_idx
    real(c_double) :: acc, diff, best_d

    if (na <= 0 .or. nb <= 0 .or. d <= 0) return

    allocate(va(d, na), vb(d, nb))
    do i = 1, na
      do k = 1, d
        va(k, i) = mat_a((i - 1) * d + k)
      end do
    end do
    do j = 1, nb
      do k = 1, d
        vb(k, j) = mat_b((j - 1) * d + k)
      end do
    end do

    if (mode == 0) then
      call zscore_cols(va, d, na)
      call zscore_cols(vb, d, nb)
    else
      call rank_cols(va, d, na)
      call rank_cols(vb, d, nb)
    end if

    ! Column-major inner loop over contiguous dim k=1..d vectorizes cleanly!
    do i = 1, na
      best_d = 1.0d300
      best_idx = 0
      do j = 1, nb
        acc = 0.0d0
        do k = 1, d
          diff = va(k, i) - vb(k, j)
          acc = acc + diff * diff
        end do
        out_dist((i - 1) * nb + j) = acc
        if (acc < best_d) then
          best_d = acc
          best_idx = j - 1
        end if
      end do
      best_b(i) = best_idx
    end do

    do j = 1, nb
      best_d = 1.0d300
      best_idx = 0
      do i = 1, na
        acc = out_dist((i - 1) * nb + j)
        if (acc < best_d) then
          best_d = acc
          best_idx = i - 1
        end if
      end do
      best_a(j) = best_idx
    end do

    deallocate(va, vb)
  end subroutine prism_f90_zscore_rank_mb

  ! --------------------------------------------------------------------------
  ! 5. Deterministic Fruchterman-Reingold Force-Directed Graph Layout Step
  ! --------------------------------------------------------------------------
  subroutine prism_f90_galaxy_relax(n, n_edges, edge_u, edge_v, pos_x, pos_y, step_scale, iters) &
      bind(C, name="prism_f90_galaxy_relax")
    integer(c_int), intent(in), value :: n, n_edges, iters
    integer(c_int), intent(in) :: edge_u(max(1, n_edges)), edge_v(max(1, n_edges))
    real(c_double), intent(inout) :: pos_x(max(1, n)), pos_y(max(1, n))
    real(c_double), intent(in), value :: step_scale

    real(c_double), allocatable :: fx(:), fy(:)
    real(c_double) :: dx, dy, dist2, dist, rep, att, disp, cap
    integer :: it, i, j, e, u, v

    if (n <= 1 .or. iters <= 0) return
    allocate(fx(n), fy(n))

    do it = 1, iters
      fx = 0.0d0
      fy = 0.0d0
      cap = step_scale * (1.0d0 - 0.65d0 * real(it - 1, c_double) / real(max(1, iters), c_double))

      ! All-pairs repulsion + gentle center gravity
      do i = 1, n
        fx(i) = fx(i) - 0.04d0 * pos_x(i)
        fy(i) = fy(i) - 0.04d0 * pos_y(i)
        do j = i + 1, n
          dx = pos_x(i) - pos_x(j)
          dy = pos_y(i) - pos_y(j)
          dist2 = dx * dx + dy * dy + 1.0d-3
          dist = sqrt(dist2)
          rep = 0.045d0 / dist2
          fx(i) = fx(i) + (dx / dist) * rep
          fy(i) = fy(i) + (dy / dist) * rep
          fx(j) = fx(j) - (dx / dist) * rep
          fy(j) = fy(j) - (dy / dist) * rep
        end do
      end do

      ! Edge spring attraction
      do e = 1, n_edges
        u = edge_u(e) + 1
        v = edge_v(e) + 1
        if (u >= 1 .and. u <= n .and. v >= 1 .and. v <= n .and. u /= v) then
          dx = pos_x(u) - pos_x(v)
          dy = pos_y(u) - pos_y(v)
          dist = sqrt(dx * dx + dy * dy + 1.0d-6)
          att = 0.16d0 * (dist - 0.34d0)
          fx(u) = fx(u) - (dx / dist) * att
          fy(u) = fy(u) - (dy / dist) * att
          fx(v) = fx(v) + (dx / dist) * att
          fy(v) = fy(v) + (dy / dist) * att
        end if
      end do

      do i = 1, n
        disp = sqrt(fx(i) * fx(i) + fy(i) * fy(i) + 1.0d-12)
        if (disp > cap) then
          pos_x(i) = pos_x(i) + (fx(i) / disp) * cap
          pos_y(i) = pos_y(i) + (fy(i) / disp) * cap
        else
          pos_x(i) = pos_x(i) + fx(i)
          pos_y(i) = pos_y(i) + fy(i)
        end if
        if (pos_x(i) > 0.92d0) pos_x(i) = 0.92d0
        if (pos_x(i) < -0.92d0) pos_x(i) = -0.92d0
        if (pos_y(i) > 0.88d0) pos_y(i) = 0.88d0
        if (pos_y(i) < -0.88d0) pos_y(i) = -0.88d0
      end do
    end do

    deallocate(fx, fy)
  end subroutine prism_f90_galaxy_relax

  ! ==========================================================================
  ! 7. PRISM-DATAGEN VECTORIZED THROUGHPUT ANOMALY DIP DETECTOR (ISO_C_BINDING)
  !    Scans (n_frames, n_hubs) column-major series: flags first argmin where
  !    min_val < 0.70 * mean (exact match to upstream prism-datagen oracle.py).
  ! ==========================================================================
  subroutine prism_f90_datagen_anomalies( &
      n_hubs, n_frames, series_col, out_anom_frame, out_min_ratio) &
      bind(C, name="prism_f90_datagen_anomalies")
    integer(c_int), value :: n_hubs, n_frames
    real(c_double), intent(in) :: series_col(n_frames, n_hubs)
    integer(c_int), intent(out) :: out_anom_frame(n_hubs)
    real(c_double), intent(out) :: out_min_ratio(n_hubs)

    integer :: h, t, lo_idx
    real(c_double) :: s_sum, s_mean, lo_val, ratio

    do h = 1, n_hubs
      if (n_frames <= 0) then
        out_anom_frame(h) = -1
        out_min_ratio(h) = 1.0d0
        cycle
      end if
      s_sum = 0.0d0
      lo_val = series_col(1, h)
      lo_idx = 1
      do t = 1, n_frames
        s_sum = s_sum + series_col(t, h)
        if (series_col(t, h) < lo_val) then
          lo_val = series_col(t, h)
          lo_idx = t
        end if
      end do
      s_mean = s_sum / real(n_frames, c_double)
      if (s_mean > 1.0d-12) then
        ratio = lo_val / s_mean
      else
        ratio = 1.0d0
      end if
      out_min_ratio(h) = ratio
      if (lo_val < s_mean * 0.7d0) then
        out_anom_frame(h) = lo_idx - 1
      else
        out_anom_frame(h) = -1
      end if
    end do
  end subroutine prism_f90_datagen_anomalies

  ! =========================== INTERNAL HELPERS =============================

  pure real(c_double) function right_tail_p(score, null_sorted, n)
    real(c_double), intent(in) :: score
    integer(c_int), intent(in) :: n
    real(c_double), intent(in) :: null_sorted(max(1, n))
    integer :: lo, hi, mid, ge
    if (n <= 0) then
      right_tail_p = 1.0d0
      return
    end if
    ! Binary search bisect_left
    lo = 1
    hi = n + 1
    do while (lo < hi)
      mid = (lo + hi) / 2
      if (null_sorted(mid) < score) then
        lo = mid + 1
      else
        hi = mid
      end if
    end do
    ge = n - (lo - 1)
    right_tail_p = (1.0d0 + real(ge, c_double)) / (1.0d0 + real(n, c_double))
  end function right_tail_p

  subroutine zscore_cols(mat, d, n)
    integer, intent(in) :: d, n
    real(c_double), intent(inout) :: mat(d, n)
    integer :: k, i
    real(c_double) :: m, v, sd
    do k = 1, d
      m = 0.0d0
      do i = 1, n
        m = m + mat(k, i)
      end do
      m = m / real(n, c_double)
      v = 0.0d0
      do i = 1, n
        v = v + (mat(k, i) - m) ** 2
      end do
      sd = sqrt(v / real(n, c_double))
      if (sd < 1.0d-300) sd = 1.0d0
      do i = 1, n
        mat(k, i) = (mat(k, i) - m) / sd
      end do
    end do
  end subroutine zscore_cols

  subroutine rank_cols(mat, d, n)
    integer, intent(in) :: d, n
    real(c_double), intent(inout) :: mat(d, n)
    real(c_double), allocatable :: col(:)
    integer, allocatable :: ord(:)
    integer :: k, i
    allocate(col(n), ord(n))
    do k = 1, d
      do i = 1, n
        col(i) = mat(k, i)
        ord(i) = i
      end do
      call argsort_doubles(col, ord, n)
      if (n > 1) then
        do i = 1, n
          mat(k, ord(i)) = real(i - 1, c_double) / real(n - 1, c_double)
        end do
      else
        mat(k, 1) = 0.5d0
      end if
    end do
    deallocate(col, ord)
  end subroutine rank_cols

  ! O(N) 3-way Dutch-National-Flag Quickselect (immune to duplicate clamped values!)
  real(c_double) function select_kth(arr, n, k_target)
    integer, intent(in) :: n, k_target
    real(c_double), intent(inout) :: arr(n)
    integer :: lo, hi, lt, gt, i
    real(c_double) :: pivot, tmp
    lo = 1
    hi = n
    do while (lo < hi)
      pivot = arr((lo + hi) / 2)
      lt = lo
      gt = hi
      i = lo
      do while (i <= gt)
        if (arr(i) < pivot) then
          tmp = arr(lt); arr(lt) = arr(i); arr(i) = tmp
          lt = lt + 1; i = i + 1
        else if (arr(i) > pivot) then
          tmp = arr(i); arr(i) = arr(gt); arr(gt) = tmp
          gt = gt - 1
        else
          i = i + 1
        end if
      end do
      if (k_target < lt) then
        hi = lt - 1
      else if (k_target > gt) then
        lo = gt + 1
      else
        select_kth = pivot
        return
      end if
    end do
    select_kth = arr(lo)
  end function select_kth

  ! Stable merge-sort argsort so ties break deterministically by original index!
  subroutine argsort_doubles(vals, ord, n)
    integer, intent(in) :: n
    real(c_double), intent(in) :: vals(n)
    integer, intent(inout) :: ord(n)
    integer, allocatable :: tmp(:)
    if (n <= 1) return
    allocate(tmp(n))
    call msort_idx(vals, ord, tmp, 1, n)
    deallocate(tmp)
  end subroutine argsort_doubles

  recursive subroutine msort_idx(vals, ord, tmp, lo, hi)
    real(c_double), intent(in) :: vals(*)
    integer, intent(inout) :: ord(*), tmp(*)
    integer, intent(in) :: lo, hi
    integer :: mid, i, j, k
    if (lo >= hi) return
    mid = (lo + hi) / 2
    call msort_idx(vals, ord, tmp, lo, mid)
    call msort_idx(vals, ord, tmp, mid + 1, hi)
    i = lo; j = mid + 1; k = lo
    do while (i <= mid .and. j <= hi)
      if (vals(ord(i)) <= vals(ord(j))) then
        tmp(k) = ord(i); i = i + 1
      else
        tmp(k) = ord(j); j = j + 1
      end if
      k = k + 1
    end do
    do while (i <= mid); tmp(k) = ord(i); i = i + 1; k = k + 1; end do
    do while (j <= hi); tmp(k) = ord(j); j = j + 1; k = k + 1; end do
    do k = lo, hi; ord(k) = tmp(k); end do
  end subroutine msort_idx

end module prism_fortran_kernel
