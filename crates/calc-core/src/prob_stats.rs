// Copyright (C) 2026 CRV Science Network (https://crvscience.com)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://gnu.org>.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DistributionKind {
    Normal,
    Exponential,
    Poisson,
    Binomial,
}

impl DistributionKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Normal => "Normal / Gaussian N(mu, sigma^2)",
            Self::Exponential => "Exponential Waiting Time Exp(lambda)",
            Self::Poisson => "Poisson Discrete Count Pois(lambda)",
            Self::Binomial => "Binomial Trials Bin(n, p)",
        }
    }
}

/// High-accuracy Abramowitz-Stegun 7.1.26 rational approximation to erf(x) (max error < 1.5e-7).
pub fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let ax = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * ax);
    let poly = t
        * (0.254829592
            + t * (-0.284496736
                + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    sign * (1.0 - poly * (-ax * ax).exp())
}

pub fn normal_pdf(x: f64, mu: f64, sigma: f64) -> f64 {
    let s = sigma.max(1e-6);
    let z = (x - mu) / s;
    (-0.5 * z * z).exp() / (s * (2.0 * PI).sqrt())
}

pub fn normal_cdf(x: f64, mu: f64, sigma: f64) -> f64 {
    let s = sigma.max(1e-6);
    let z = (x - mu) / (s * std::f64::consts::SQRT_2);
    0.5 * (1.0 + erf_approx(z))
}

pub fn exponential_pdf(x: f64, rate: f64) -> f64 {
    if x < 0.0 || rate <= 0.0 {
        0.0
    } else {
        rate * (-rate * x).exp()
    }
}

pub fn exponential_cdf(x: f64, rate: f64) -> f64 {
    if x <= 0.0 || rate <= 0.0 {
        0.0
    } else {
        1.0 - (-rate * x).exp()
    }
}

const LANCZOS_G: f64 = 7.0;
const LANCZOS_COEFFS: [f64; 9] = [
    0.999_999_999_999_809_9,
    676.520_368_121_885_1,
    -1_259.139_216_722_402_8,
    771.323_428_777_653_1,
    -176.615_029_162_140_6,
    12.507_343_278_686_905,
    -0.138_571_095_265_720_12,
    9.984_369_578_019_572e-6,
    1.505_632_735_149_311_6e-7,
];

/// Fast O(1) Lanczos approximation to ln(Gamma(z)) for positive real z (with reflection for z < 0.5).
pub fn ln_gamma(z: f64) -> f64 {
    if !z.is_finite() {
        return f64::NAN;
    }
    if z < 0.5 {
        let s = (PI * z).sin();
        if s == 0.0 {
            return f64::INFINITY;
        }
        return PI.ln() - s.abs().ln() - ln_gamma(1.0 - z);
    }
    let zm1 = z - 1.0;
    let mut x = LANCZOS_COEFFS[0];
    for (idx, &coeff) in LANCZOS_COEFFS.iter().enumerate().skip(1) {
        x += coeff / (zm1 + idx as f64);
    }
    let t = zm1 + LANCZOS_G + 0.5;
    0.5 * (2.0 * PI).ln() + (zm1 + 0.5) * t.ln() - t + x.ln()
}

pub fn ln_gamma_int(n: u32) -> f64 {
    // ln((n-1)!) for integer factorials
    if n == 0 {
        f64::INFINITY
    } else if n <= 2 {
        0.0
    } else {
        ln_gamma(n as f64)
    }
}

pub fn ln_factorial(k: u32) -> f64 {
    if k <= 1 {
        0.0
    } else {
        ln_gamma((k as f64) + 1.0)
    }
}

pub fn poisson_pmf(k: u32, lambda: f64) -> f64 {
    if lambda <= 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    ((k as f64) * lambda.ln() - lambda - ln_factorial(k)).exp()
}

pub fn binomial_pmf(k: u32, n: u32, p: f64) -> f64 {
    if k > n {
        return 0.0;
    }
    let pc = p.clamp(0.0, 1.0);
    if pc <= 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    if pc >= 1.0 {
        return if k == n { 1.0 } else { 0.0 };
    }
    let ln_choose = ln_factorial(n) - ln_factorial(k) - ln_factorial(n - k);
    (ln_choose + (k as f64) * pc.ln() + ((n - k) as f64) * (1.0 - pc).ln()).exp()
}

#[derive(Debug, Clone, Copy)]
pub struct BayesDiagnosticSummary {
    pub prior: f64,
    pub sensitivity: f64,
    pub specificity: f64,
    pub false_positive_rate: f64,
    pub marginal_positive: f64,
    pub posterior_given_pos: f64,
    pub posterior_given_neg: f64,
}

pub fn compute_bayes_binary(
    prior: f64,
    sensitivity: f64,
    specificity: f64,
) -> BayesDiagnosticSummary {
    let p = prior.clamp(0.0, 1.0);
    let sens = sensitivity.clamp(0.0, 1.0);
    let spec = specificity.clamp(0.0, 1.0);
    let fpr = 1.0 - spec;
    let p_pos = sens * p + fpr * (1.0 - p);
    let post_pos = if p_pos > 1e-12 {
        (sens * p) / p_pos
    } else {
        0.0
    };
    let p_neg = (1.0 - sens) * p + spec * (1.0 - p);
    let post_neg = if p_neg > 1e-12 {
        ((1.0 - sens) * p) / p_neg
    } else {
        0.0
    };

    BayesDiagnosticSummary {
        prior: p,
        sensitivity: sens,
        specificity: spec,
        false_positive_rate: fpr,
        marginal_positive: p_pos,
        posterior_given_pos: post_pos,
        posterior_given_neg: post_neg,
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct OlsRegressionSummary {
    pub n: usize,
    pub df: usize,
    pub mean_x: f64,
    pub mean_y: f64,
    pub slope: f64,
    pub intercept: f64,
    pub r_corr: f64,
    pub r_squared: f64,
    pub residual_std_err: f64,
    pub slope_std_err: f64,
    pub t_statistic: f64,
    pub f_statistic: f64,
    pub slope_p_value: f64,
    pub slope_ci95_low: f64,
    pub slope_ci95_high: f64,
    pub durbin_watson: f64,
}

/// Evaluates the continued fraction for the regularized incomplete beta function `I_x(a, b)`
/// via modified Lentz iteration.
fn betacf(x: f64, a: f64, b: f64) -> f64 {
    const MAX_IT: usize = 200;
    const EPS: f64 = 3.0e-14;
    const FPMIN: f64 = 1.0e-30;

    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0_f64;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;

    for m in 1..=MAX_IT {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        let aa_even = mf * (b - mf) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa_even * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_even / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;

        let aa_odd = -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa_odd * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_odd / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

/// Regularized incomplete beta function `I_x(a, b)` for `x in [0, 1]` and `a, b > 0`.
pub fn regularized_incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if !x.is_finite() || !a.is_finite() || !b.is_finite() || a <= 0.0 || b <= 0.0 {
        return f64::NAN;
    }
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let ln_bt = ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln();
    let bt = ln_bt.exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        (bt * betacf(x, a, b) / a).clamp(0.0, 1.0)
    } else {
        (1.0 - bt * betacf(1.0 - x, b, a) / b).clamp(0.0, 1.0)
    }
}

/// Exact two-tailed Student-t p-value `P(|T_df| >= |t_stat|)` via `I_{df/(df+t^2)}(df/2, 1/2)`.
pub fn student_t_two_tailed_p(t_stat: f64, df: usize) -> f64 {
    if df == 0 || !t_stat.is_finite() {
        return if t_stat.is_infinite() { 0.0 } else { f64::NAN };
    }
    let v = df as f64;
    let x = v / (v + t_stat * t_stat);
    regularized_incomplete_beta(x, 0.5 * v, 0.5).clamp(0.0, 1.0)
}

/// Acklam minimax rational approximation to the inverse standard normal CDF `Phi^{-1}(p)`.
pub fn normal_quantile(p: f64) -> f64 {
    if !p.is_finite() || p < 0.0 || p > 1.0 {
        return f64::NAN;
    }
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    if p == 1.0 {
        return f64::INFINITY;
    }
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_690e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239e0,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838e0,
        -2.549_732_539_343_734e0,
        4.374_664_141_464_968e0,
        2.938_163_982_698_783e0,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996e0,
        3.754_408_661_907_416e0,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

/// Two-sided 95% Student-t critical value `t_{0.975, df}` (exact table for small `df <= 30`,
/// Cornish-Fisher asymptotic expansion for `df > 30`).
pub fn student_t_crit_95(df: usize) -> f64 {
    const TABLE: [f64; 30] = [
        12.706_204_7, 4.302_652_7, 3.182_446_3, 2.776_445_1, 2.570_581_8,
        2.446_911_8, 2.364_624_3, 2.306_004_1, 2.262_157_2, 2.228_138_9,
        2.200_985_2, 2.178_812_8, 2.160_368_7, 2.144_786_7, 2.131_449_5,
        2.119_905_3, 2.109_815_6, 2.100_922_0, 2.093_024_1, 2.085_963_4,
        2.079_613_8, 2.073_873_1, 2.068_657_6, 2.063_898_6, 2.059_538_6,
        2.055_529_4, 2.051_830_5, 2.048_407_1, 2.045_229_6, 2.042_272_5,
    ];
    if df == 0 {
        return f64::INFINITY;
    }
    if df <= TABLE.len() {
        return TABLE[df - 1];
    }
    let v = df as f64;
    let z = 1.959_963_984_540_054;
    let z2 = z * z;
    let z3 = z2 * z;
    let z5 = z3 * z2;
    z + (z3 + z) / (4.0 * v) + (5.0 * z5 + 16.0 * z3 + 3.0 * z) / (96.0 * v * v)
}

pub fn fit_ols_linear(points: &[[f64; 2]]) -> Option<OlsRegressionSummary> {
    let finite: Vec<[f64; 2]> = points
        .iter()
        .copied()
        .filter(|p| p[0].is_finite() && p[1].is_finite())
        .collect();
    let n = finite.len();
    // Require n >= 3 finite points so residual degrees of freedom (df = n - 2) >= 1.
    if n <= 2 {
        return None;
    }
    let nf = n as f64;
    let mean_x = finite.iter().map(|p| p[0]).sum::<f64>() / nf;
    let mean_y = finite.iter().map(|p| p[1]).sum::<f64>() / nf;

    let mut sxx = 0.0;
    let mut syy = 0.0;
    let mut sxy = 0.0;
    for p in &finite {
        let dx = p[0] - mean_x;
        let dy = p[1] - mean_y;
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    if !sxx.is_finite() || sxx <= 1e-12 {
        return None;
    }
    let slope = sxy / sxx;
    let intercept = mean_y - slope * mean_x;
    if !slope.is_finite() || !intercept.is_finite() {
        return None;
    }
    let r_corr = if syy > 1e-12 {
        (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let r_squared = r_corr * r_corr;

    // Order residuals by predictor x for sequential Durbin-Watson autocorrelation diagnostic.
    let mut ordered = finite;
    ordered.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let residuals: Vec<f64> = ordered
        .iter()
        .map(|p| p[1] - (intercept + slope * p[0]))
        .collect();
    let sse: f64 = residuals.iter().map(|r| r * r).sum();
    if !sse.is_finite() {
        return None;
    }
    let df_usize = n - 2;
    let dof = df_usize as f64;
    let residual_std_err = (sse / dof).sqrt();
    let slope_std_err = residual_std_err / sxx.sqrt();
    let t_statistic = if slope_std_err > 1e-15 {
        slope / slope_std_err
    } else if slope.abs() > 1e-15 {
        slope.signum() * 1e12
    } else {
        0.0
    };
    let f_statistic = t_statistic * t_statistic;
    let slope_p_value = student_t_two_tailed_p(t_statistic, df_usize);
    let t_crit = student_t_crit_95(df_usize);
    let half_width = t_crit * slope_std_err;
    let slope_ci95_low = slope - half_width;
    let slope_ci95_high = slope + half_width;
    let durbin_watson = if sse > 1e-24 {
        let diff_sq: f64 = residuals.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
        (diff_sq / sse).clamp(0.0, 4.0)
    } else {
        2.0
    };

    Some(OlsRegressionSummary {
        n,
        df: df_usize,
        mean_x,
        mean_y,
        slope,
        intercept,
        r_corr,
        r_squared,
        residual_std_err,
        slope_std_err,
        t_statistic,
        f_statistic,
        slope_p_value,
        slope_ci95_low,
        slope_ci95_high,
        durbin_watson,
    })
}

/// Evaluates the regularized lower incomplete gamma function `P(a, x) = gamma(a, x) / Gamma(a)`
/// using the power series for `x < a + 1` and modified Lentz continued fraction for `x >= a + 1`.
pub fn regularized_gamma_p(a: f64, x: f64) -> f64 {
    if !a.is_finite() || !x.is_finite() || a <= 0.0 || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    const MAX_IT: usize = 300;
    const EPS: f64 = 3.0e-14;
    const FPMIN: f64 = 1.0e-30;
    let gln = ln_gamma(a);

    if x < a + 1.0 {
        let mut ap = a;
        let mut sum = 1.0 / a;
        let mut del = sum;
        for _ in 0..MAX_IT {
            ap += 1.0;
            del *= x / ap;
            sum += del;
            if del.abs() < sum.abs() * EPS {
                break;
            }
        }
        (sum * (-x + a * x.ln() - gln).exp()).clamp(0.0, 1.0)
    } else {
        let mut b = x + 1.0 - a;
        let mut c = 1.0 / FPMIN;
        let mut d = 1.0 / b.max(FPMIN);
        let mut h = d;
        for i in 1..=MAX_IT {
            let fi = i as f64;
            let an = -fi * (fi - a);
            b += 2.0;
            d = an * d + b;
            if d.abs() < FPMIN {
                d = FPMIN;
            }
            c = b + an / c;
            if c.abs() < FPMIN {
                c = FPMIN;
            }
            d = 1.0 / d;
            let del = d * c;
            h *= del;
            if (del - 1.0).abs() < EPS {
                break;
            }
        }
        let q = ((-x + a * x.ln() - gln).exp() * h).clamp(0.0, 1.0);
        (1.0 - q).clamp(0.0, 1.0)
    }
}

/// Exact upper-tail p-value `P(Chi^2_df >= chi2)` via the regularized incomplete gamma function.
pub fn chi_square_upper_tail_p(chi2: f64, df: usize) -> f64 {
    if !chi2.is_finite() || df == 0 {
        return f64::NAN;
    }
    if chi2 <= 0.0 {
        return 1.0;
    }
    (1.0 - regularized_gamma_p(0.5 * (df as f64), 0.5 * chi2)).clamp(0.0, 1.0)
}

/// Two-tailed Student-t p-value for arbitrary positive real degrees of freedom `df_real`
/// (supporting Welch-Satterthwaite fractional degrees of freedom).
pub fn student_t_two_tailed_p_real(t_stat: f64, df_real: f64) -> f64 {
    if !t_stat.is_finite() || !df_real.is_finite() || df_real <= 0.0 {
        return f64::NAN;
    }
    let t2 = t_stat * t_stat;
    let x = df_real / (df_real + t2);
    regularized_incomplete_beta(x, 0.5 * df_real, 0.5).clamp(0.0, 1.0)
}

/// Critical value `t_{1 - alpha/2, df_real}` solving `student_t_two_tailed_p_real(t, df_real) = alpha`.
pub fn student_t_critical_two_tailed(alpha: f64, df_real: f64) -> f64 {
    if !alpha.is_finite() || !df_real.is_finite() || alpha <= 0.0 || alpha >= 1.0 || df_real <= 0.0 {
        return f64::NAN;
    }
    let mut lo = 0.0_f64;
    let mut hi = 4.0_f64;
    while student_t_two_tailed_p_real(hi, df_real) > alpha && hi < 1.0e6 {
        hi *= 2.0;
    }
    for _ in 0..72 {
        let mid = 0.5 * (lo + hi);
        if student_t_two_tailed_p_real(mid, df_real) > alpha {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[derive(Debug, Clone, Serialize)]
pub struct TwoSampleInferenceSummary {
    pub schema: String,
    pub n_a: usize,
    pub n_b: usize,
    pub mean_a: f64,
    pub mean_b: f64,
    pub sd_a: f64,
    pub sd_b: f64,
    pub diff_mean: f64,
    pub se_diff_welch: f64,
    pub t_welch: f64,
    pub df_welch: f64,
    pub p_value_welch: f64,
    pub alpha: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub cohens_d: f64,
    pub hedges_g: f64,
    pub achieved_power_approx: f64,
}

impl TwoSampleInferenceSummary {
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn to_csv(&self) -> String {
        format!(
            "n_a,n_b,mean_a,mean_b,sd_a,sd_b,diff_mean,se_diff_welch,t_welch,df_welch,p_value_welch,alpha,ci_low,ci_high,cohens_d,hedges_g,achieved_power_approx\n\
             {},{},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{:.6},{:.8e},{:.4},{:.8},{:.8},{:.6},{:.6},{:.6}\n",
            self.n_a,
            self.n_b,
            self.mean_a,
            self.mean_b,
            self.sd_a,
            self.sd_b,
            self.diff_mean,
            self.se_diff_welch,
            self.t_welch,
            self.df_welch,
            self.p_value_welch,
            self.alpha,
            self.ci_low,
            self.ci_high,
            self.cohens_d,
            self.hedges_g,
            self.achieved_power_approx,
        )
    }
}

/// Runs a two-sample unequal-variance Welch's t-test with exact Welch-Satterthwaite fractional
/// degrees of freedom, exact two-sided `(1 - alpha)` confidence interval for `mu_A - mu_B`,
/// pooled Cohen's `d`, small-sample bias-corrected Hedges' `g`, and achieved power approximation.
pub fn run_two_sample_inference(
    sample_a: &[f64],
    sample_b: &[f64],
    alpha: f64,
) -> Option<TwoSampleInferenceSummary> {
    let a: Vec<f64> = sample_a.iter().copied().filter(|v| v.is_finite()).collect();
    let b: Vec<f64> = sample_b.iter().copied().filter(|v| v.is_finite()).collect();
    let n_a = a.len();
    let n_b = b.len();
    if n_a < 2 || n_b < 2 || !alpha.is_finite() || alpha <= 0.0 || alpha >= 1.0 {
        return None;
    }

    let mean_a = a.iter().sum::<f64>() / (n_a as f64);
    let mean_b = b.iter().sum::<f64>() / (n_b as f64);
    let var_a = a.iter().map(|x| (x - mean_a).powi(2)).sum::<f64>() / ((n_a - 1) as f64);
    let var_b = b.iter().map(|x| (x - mean_b).powi(2)).sum::<f64>() / ((n_b - 1) as f64);
    let sd_a = var_a.sqrt();
    let sd_b = var_b.sqrt();

    let v_a = var_a / (n_a as f64);
    let v_b = var_b / (n_b as f64);
    let v_sum = v_a + v_b;
    let diff_mean = mean_a - mean_b;
    let se_diff_welch = v_sum.sqrt();

    let (t_welch, df_welch) = if se_diff_welch > 1e-15 {
        let num = v_sum * v_sum;
        let den = (v_a * v_a) / ((n_a - 1) as f64) + (v_b * v_b) / ((n_b - 1) as f64);
        let df = if den > 1e-30 {
            (num / den).max(1.0)
        } else {
            (n_a + n_b - 2) as f64
        };
        (diff_mean / se_diff_welch, df)
    } else if diff_mean.abs() > 1e-15 {
        (diff_mean.signum() * 1e12, (n_a + n_b - 2) as f64)
    } else {
        (0.0, (n_a + n_b - 2) as f64)
    };

    let p_value_welch = student_t_two_tailed_p_real(t_welch, df_welch);
    let t_crit = student_t_critical_two_tailed(alpha, df_welch);
    let half_w = t_crit * se_diff_welch;
    let ci_low = diff_mean - half_w;
    let ci_high = diff_mean + half_w;

    let df_pooled = (n_a + n_b - 2) as f64;
    let s_pooled = ((((n_a - 1) as f64) * var_a + ((n_b - 1) as f64) * var_b) / df_pooled).sqrt();
    let cohens_d = if s_pooled > 1e-15 {
        diff_mean / s_pooled
    } else {
        0.0
    };
    let j_corr = 1.0 - 3.0 / (4.0 * df_pooled - 1.0);
    let hedges_g = cohens_d * j_corr;

    let z_crit = normal_quantile(1.0 - 0.5 * alpha);
    let ncp = t_welch.abs();
    let power = (1.0 - normal_cdf(z_crit - ncp, 0.0, 1.0) + normal_cdf(-z_crit - ncp, 0.0, 1.0))
        .clamp(0.0, 1.0);

    Some(TwoSampleInferenceSummary {
        schema: "calclab_two_sample_welch_v1".to_string(),
        n_a,
        n_b,
        mean_a,
        mean_b,
        sd_a,
        sd_b,
        diff_mean,
        se_diff_welch,
        t_welch,
        df_welch,
        p_value_welch,
        alpha,
        ci_low,
        ci_high,
        cohens_d,
        hedges_g,
        achieved_power_approx: power,
    })
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ChiSquareGoodnessOfFit {
    pub bins: usize,
    pub df: usize,
    pub chi_square: f64,
    pub p_value: f64,
}

/// Pearson Chi-Square goodness-of-fit test over `k >= 2` bins with strictly positive expected counts.
pub fn goodness_of_fit_chi_square(
    observed: &[f64],
    expected: &[f64],
) -> Option<ChiSquareGoodnessOfFit> {
    if observed.len() != expected.len() || observed.len() < 2 {
        return None;
    }
    let mut chi2 = 0.0_f64;
    for (&o, &e) in observed.iter().zip(expected.iter()) {
        if !o.is_finite() || !e.is_finite() || o < 0.0 || e <= 0.0 {
            return None;
        }
        let d = o - e;
        chi2 += (d * d) / e;
    }
    let df = observed.len() - 1;
    let p_value = chi_square_upper_tail_p(chi2, df);
    Some(ChiSquareGoodnessOfFit {
        bins: observed.len(),
        df,
        chi_square: chi2,
        p_value,
    })
}

/// Exact Fisher-Snedecor F-distribution upper-tail probability `P(F_{df1, df2} >= f_stat)`
/// via the regularized incomplete beta identity `I_{df2 / (df2 + df1 * f)}(df2/2, df1/2)`.
pub fn f_upper_tail_p(f_stat: f64, df1: f64, df2: f64) -> f64 {
    if !f_stat.is_finite() || !df1.is_finite() || !df2.is_finite() || df1 <= 0.0 || df2 <= 0.0 {
        return f64::NAN;
    }
    if f_stat <= 0.0 {
        return 1.0;
    }
    let x = df2 / (df2 + df1 * f_stat);
    regularized_incomplete_beta(x, 0.5 * df2, 0.5 * df1).clamp(0.0, 1.0)
}

#[derive(Debug, Clone, Serialize)]
pub struct OneWayAnovaGroupStats {
    pub group_index: usize,
    pub n: usize,
    pub mean: f64,
    pub sd: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct OneWayAnovaSummary {
    pub schema: String,
    pub group_count: usize,
    pub total_n: usize,
    pub grand_mean: f64,
    pub ss_between: f64,
    pub ss_within: f64,
    pub ss_total: f64,
    pub df_between: usize,
    pub df_within: usize,
    pub ms_between: f64,
    pub ms_within: f64,
    pub f_stat: f64,
    pub p_value: f64,
    pub eta_squared: f64,
    pub omega_squared: f64,
    pub alpha: f64,
    pub significant_at_alpha: bool,
    pub groups: Vec<OneWayAnovaGroupStats>,
}

impl OneWayAnovaSummary {
    pub fn to_csv(&self) -> String {
        format!(
            "group_count,total_n,grand_mean,ss_between,ss_within,ss_total,df_between,df_within,ms_between,ms_within,f_stat,p_value,eta_squared,omega_squared,alpha,significant_at_alpha\n{},{},{:.8},{:.8},{:.8},{:.8},{},{},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8},{:.4},{}\n",
            self.group_count,
            self.total_n,
            self.grand_mean,
            self.ss_between,
            self.ss_within,
            self.ss_total,
            self.df_between,
            self.df_within,
            self.ms_between,
            self.ms_within,
            self.f_stat,
            self.p_value,
            self.eta_squared,
            self.omega_squared,
            self.alpha,
            self.significant_at_alpha,
        )
    }
}

/// Runs an exact One-Way ANOVA across `k >= 2` groups (`total_n > k`), computing
/// `SS_between`, `SS_within`, `MS_between`, `MS_within`, Fisher `F`, exact `p`-value,
/// `eta^2`, and unbiased `omega^2`.
pub fn run_one_way_anova(groups: &[&[f64]], alpha: f64) -> Option<OneWayAnovaSummary> {
    if groups.len() < 2 || !alpha.is_finite() || alpha <= 0.0 || alpha >= 1.0 {
        return None;
    }
    let mut cleaned: Vec<Vec<f64>> = Vec::with_capacity(groups.len());
    let mut total_n = 0usize;
    let mut grand_sum = 0.0_f64;
    for g in groups {
        let vals: Vec<f64> = g.iter().copied().filter(|v| v.is_finite()).collect();
        if vals.is_empty() {
            return None;
        }
        total_n += vals.len();
        grand_sum += vals.iter().sum::<f64>();
        cleaned.push(vals);
    }
    let k = cleaned.len();
    if total_n <= k {
        return None;
    }
    let grand_mean = grand_sum / total_n as f64;

    let mut ss_between = 0.0_f64;
    let mut ss_within = 0.0_f64;
    let mut group_stats = Vec::with_capacity(k);
    for (idx, vals) in cleaned.iter().enumerate() {
        let n = vals.len();
        let mean = vals.iter().sum::<f64>() / n as f64;
        let ss_g: f64 = vals.iter().map(|&x| (x - mean).powi(2)).sum();
        let sd = if n > 1 {
            (ss_g / (n - 1) as f64).sqrt()
        } else {
            0.0
        };
        ss_between += n as f64 * (mean - grand_mean).powi(2);
        ss_within += ss_g;
        group_stats.push(OneWayAnovaGroupStats {
            group_index: idx + 1,
            n,
            mean,
            sd,
        });
    }

    let ss_total = ss_between + ss_within;
    let df_between = k - 1;
    let df_within = total_n - k;
    let ms_between = ss_between / df_between as f64;
    let ms_within = ss_within / df_within as f64;

    let (f_stat, p_value) = if ms_within > 1e-18 {
        let f = ms_between / ms_within;
        (f, f_upper_tail_p(f, df_between as f64, df_within as f64))
    } else if ms_between > 1e-18 {
        (f64::INFINITY, 0.0)
    } else {
        (0.0, 1.0)
    };

    let eta_squared = if ss_total > 1e-18 {
        (ss_between / ss_total).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let omega_squared = if ss_total + ms_within > 1e-18 {
        ((ss_between - df_between as f64 * ms_within) / (ss_total + ms_within)).clamp(0.0, 1.0)
    } else {
        0.0
    };

    Some(OneWayAnovaSummary {
        schema: "calclab_one_way_anova_v1".to_string(),
        group_count: k,
        total_n,
        grand_mean,
        ss_between,
        ss_within,
        ss_total,
        df_between,
        df_within,
        ms_between,
        ms_within,
        f_stat,
        p_value,
        eta_squared,
        omega_squared,
        alpha,
        significant_at_alpha: p_value < alpha,
        groups: group_stats,
    })
}

/// Computes 1-based midranks (average ranks for ties) and the tie-correction cubic sum
/// `sum(t_k^3 - t_k)` plus count of tied groups.
fn compute_midranks(values: &[f64]) -> (Vec<f64>, f64, usize) {
    let n = values.len();
    let mut indexed: Vec<(usize, f64)> = values.iter().copied().enumerate().collect();
    indexed.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut ranks = vec![0.0_f64; n];
    let mut tie_sum = 0.0_f64;
    let mut tie_groups = 0usize;
    let mut i = 0usize;
    while i < n {
        let mut j = i + 1;
        while j < n && (indexed[j].1 - indexed[i].1).abs() <= 1e-12 {
            j += 1;
        }
        let count = j - i;
        let avg_rank = 0.5 * ((i + 1) as f64 + j as f64);
        for item in &indexed[i..j] {
            ranks[item.0] = avg_rank;
        }
        if count > 1 {
            let t = count as f64;
            tie_sum += t * t * t - t;
            tie_groups += 1;
        }
        i = j;
    }
    (ranks, tie_sum, tie_groups)
}

#[derive(Debug, Clone, Serialize)]
pub struct MannWhitneyUSummary {
    pub schema: String,
    pub n_a: usize,
    pub n_b: usize,
    pub rank_sum_a: f64,
    pub rank_sum_b: f64,
    pub u_a: f64,
    pub u_b: f64,
    pub u_min: f64,
    pub tie_groups: usize,
    pub z_stat: f64,
    pub p_value_two_tailed: f64,
    pub rank_biserial_r: f64,
    pub cliff_delta: f64,
    pub alpha: f64,
    pub significant_at_alpha: bool,
}

impl MannWhitneyUSummary {
    pub fn to_csv(&self) -> String {
        format!(
            "n_a,n_b,rank_sum_a,rank_sum_b,u_a,u_b,u_min,tie_groups,z_stat,p_value_two_tailed,rank_biserial_r,cliff_delta,alpha,significant_at_alpha\n{},{},{:.4},{:.4},{:.4},{:.4},{:.4},{},{:.6},{:.8e},{:.6},{:.6},{:.4},{}\n",
            self.n_a,
            self.n_b,
            self.rank_sum_a,
            self.rank_sum_b,
            self.u_a,
            self.u_b,
            self.u_min,
            self.tie_groups,
            self.z_stat,
            self.p_value_two_tailed,
            self.rank_biserial_r,
            self.cliff_delta,
            self.alpha,
            self.significant_at_alpha,
        )
    }
}

/// Non-parametric two-sample Mann-Whitney U (Wilcoxon rank-sum) test with exact midrank tie
/// correction, continuity-corrected normal approximation `z`, two-tailed `p`-value, and
/// rank-biserial correlation / Cliff's `delta`.
pub fn run_mann_whitney_u(
    sample_a: &[f64],
    sample_b: &[f64],
    alpha: f64,
) -> Option<MannWhitneyUSummary> {
    if !alpha.is_finite() || alpha <= 0.0 || alpha >= 1.0 {
        return None;
    }
    let a: Vec<f64> = sample_a.iter().copied().filter(|v| v.is_finite()).collect();
    let b: Vec<f64> = sample_b.iter().copied().filter(|v| v.is_finite()).collect();
    let n_a = a.len();
    let n_b = b.len();
    if n_a < 2 || n_b < 2 {
        return None;
    }

    let mut pooled = Vec::with_capacity(n_a + n_b);
    pooled.extend_from_slice(&a);
    pooled.extend_from_slice(&b);
    let (ranks, tie_sum, tie_groups) = compute_midranks(&pooled);

    let rank_sum_a: f64 = ranks[..n_a].iter().sum();
    let rank_sum_b: f64 = ranks[n_a..].iter().sum();
    let nf_a = n_a as f64;
    let nf_b = n_b as f64;
    let n_tot = (n_a + n_b) as f64;

    let u_a = (rank_sum_a - 0.5 * nf_a * (nf_a + 1.0)).max(0.0);
    let u_b = (nf_a * nf_b - u_a).max(0.0);
    let u_min = u_a.min(u_b);

    let mean_u = 0.5 * nf_a * nf_b;
    let tie_term = if n_tot > 1.0 {
        tie_sum / (n_tot * (n_tot - 1.0))
    } else {
        0.0
    };
    let var_u = (nf_a * nf_b / 12.0) * ((n_tot + 1.0) - tie_term).max(0.0);
    let (z_stat, p_value_two_tailed) = if var_u > 1e-18 {
        let diff = (u_a - mean_u).abs();
        let z_mag = (diff - 0.5).max(0.0) / var_u.sqrt();
        if z_mag <= 1e-15 {
            (0.0, 1.0)
        } else {
            let z = z_mag * (u_a - mean_u).signum();
            let p = (2.0 * (1.0 - normal_cdf(z_mag, 0.0, 1.0))).clamp(0.0, 1.0);
            (z, p)
        }
    } else {
        (0.0, 1.0)
    };

    let rank_biserial_r = ((2.0 * u_a) / (nf_a * nf_b) - 1.0).clamp(-1.0, 1.0);
    let cliff_delta = rank_biserial_r;

    Some(MannWhitneyUSummary {
        schema: "calclab_mann_whitney_u_v1".to_string(),
        n_a,
        n_b,
        rank_sum_a,
        rank_sum_b,
        u_a,
        u_b,
        u_min,
        tie_groups,
        z_stat,
        p_value_two_tailed,
        rank_biserial_r,
        cliff_delta,
        alpha,
        significant_at_alpha: p_value_two_tailed < alpha,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct SpearmanRankSummary {
    pub schema: String,
    pub n: usize,
    pub rho: f64,
    pub t_stat: f64,
    pub df: usize,
    pub p_value_two_tailed: f64,
    pub tie_groups_x: usize,
    pub tie_groups_y: usize,
}

impl SpearmanRankSummary {
    pub fn to_csv(&self) -> String {
        format!(
            "n,rho,t_stat,df,p_value_two_tailed,tie_groups_x,tie_groups_y\n{},{:.8},{:.6},{},{:.8e},{},{}\n",
            self.n,
            self.rho,
            self.t_stat,
            self.df,
            self.p_value_two_tailed,
            self.tie_groups_x,
            self.tie_groups_y,
        )
    }
}

/// Tie-adjusted Spearman rank correlation `rho` with Student-t two-tailed `p`-value (`df = n - 2`).
pub fn compute_spearman_rank_correlation(x: &[f64], y: &[f64]) -> Option<SpearmanRankSummary> {
    if x.len() != y.len() || x.len() < 3 {
        return None;
    }
    let mut xs = Vec::with_capacity(x.len());
    let mut ys = Vec::with_capacity(y.len());
    for (&xi, &yi) in x.iter().zip(y.iter()) {
        if xi.is_finite() && yi.is_finite() {
            xs.push(xi);
            ys.push(yi);
        }
    }
    let n = xs.len();
    if n < 3 {
        return None;
    }
    let (rx, _, tie_groups_x) = compute_midranks(&xs);
    let (ry, _, tie_groups_y) = compute_midranks(&ys);

    let mean_rx = rx.iter().sum::<f64>() / n as f64;
    let mean_ry = ry.iter().sum::<f64>() / n as f64;
    let mut sxy = 0.0_f64;
    let mut sxx = 0.0_f64;
    let mut syy = 0.0_f64;
    for i in 0..n {
        let dx = rx[i] - mean_rx;
        let dy = ry[i] - mean_ry;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx <= 1e-18 || syy <= 1e-18 {
        return None;
    }
    let rho = (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0);
    let df = n - 2;
    let (t_stat, p_value_two_tailed) = if (1.0 - rho * rho) <= 1e-15 {
        (rho.signum() * 1e12, 0.0)
    } else {
        let t = rho * ((df as f64) / (1.0 - rho * rho)).sqrt();
        let p = student_t_two_tailed_p_real(t, df as f64);
        (t, p)
    };

    Some(SpearmanRankSummary {
        schema: "calclab_spearman_rank_v1".to_string(),
        n,
        rho,
        t_stat,
        df,
        p_value_two_tailed,
        tie_groups_x,
        tie_groups_y,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct KruskalWallisGroupStats {
    pub group_index: usize,
    pub n: usize,
    pub mean_rank: f64,
    pub median: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct KruskalWallisSummary {
    pub schema: String,
    pub group_count: usize,
    pub total_n: usize,
    pub df: usize,
    pub h_uncorrected: f64,
    pub tie_correction_factor: f64,
    pub h_adjusted: f64,
    pub p_value: f64,
    pub epsilon_squared: f64,
    pub eta_squared_h: f64,
    pub tie_groups: usize,
    pub alpha: f64,
    pub significant_at_alpha: bool,
    pub groups: Vec<KruskalWallisGroupStats>,
}

impl KruskalWallisSummary {
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn to_csv(&self) -> String {
        format!(
            "group_count,total_n,df,h_uncorrected,tie_correction_factor,h_adjusted,p_value,epsilon_squared,eta_squared_h,tie_groups,alpha,significant_at_alpha\n\
             {},{},{},{:.8},{:.8},{:.8},{:.8e},{:.8},{:.8},{},{:.4},{}\n",
            self.group_count,
            self.total_n,
            self.df,
            self.h_uncorrected,
            self.tie_correction_factor,
            self.h_adjusted,
            self.p_value,
            self.epsilon_squared,
            self.eta_squared_h,
            self.tie_groups,
            self.alpha,
            self.significant_at_alpha,
        )
    }
}

/// Non-parametric multi-group Kruskal-Wallis H test across `k >= 2` groups (`total_n > k`),
/// with exact midrank tie correction, asymptotic Chi-Square `p`-value (`df = k - 1`),
/// Tomczak & Tomczak (2014) rank effect sizes (`epsilon_squared`, `eta_squared_h`), and
/// per-group mean ranks and medians.
pub fn run_kruskal_wallis(groups: &[&[f64]], alpha: f64) -> Option<KruskalWallisSummary> {
    if groups.len() < 2 || !alpha.is_finite() || alpha <= 0.0 || alpha >= 1.0 {
        return None;
    }
    let mut cleaned: Vec<Vec<f64>> = Vec::with_capacity(groups.len());
    let mut pooled = Vec::new();
    for g in groups {
        let vals: Vec<f64> = g.iter().copied().filter(|v| v.is_finite()).collect();
        if vals.is_empty() {
            return None;
        }
        pooled.extend_from_slice(&vals);
        cleaned.push(vals);
    }
    let k = cleaned.len();
    let total_n = pooled.len();
    if total_n <= k {
        return None;
    }

    let (ranks, tie_sum, tie_groups) = compute_midranks(&pooled);
    let nf = total_n as f64;

    let mut offset = 0usize;
    let mut sum_r2_over_n = 0.0_f64;
    let mut group_stats = Vec::with_capacity(k);
    for (idx, vals) in cleaned.iter().enumerate() {
        let n_i = vals.len();
        let r_sum: f64 = ranks[offset..offset + n_i].iter().sum();
        offset += n_i;
        let mean_rank = r_sum / (n_i as f64);
        sum_r2_over_n += (r_sum * r_sum) / (n_i as f64);

        let mut sorted_vals = vals.clone();
        sorted_vals.sort_by(|a, b| a.total_cmp(b));
        let median = if n_i % 2 == 1 {
            sorted_vals[n_i / 2]
        } else {
            0.5 * (sorted_vals[n_i / 2 - 1] + sorted_vals[n_i / 2])
        };

        group_stats.push(KruskalWallisGroupStats {
            group_index: idx + 1,
            n: n_i,
            mean_rank,
            median,
        });
    }

    let h_uncorrected =
        ((12.0 / (nf * (nf + 1.0))) * sum_r2_over_n - 3.0 * (nf + 1.0)).max(0.0);
    let denom_ties = nf * nf * nf - nf;
    let tie_correction_factor = if denom_ties > 0.0 {
        (1.0 - tie_sum / denom_ties).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let h_adjusted = if tie_correction_factor > 1e-15 {
        (h_uncorrected / tie_correction_factor).max(0.0)
    } else {
        0.0
    };

    let df = k - 1;
    let p_value = if h_adjusted <= 1e-15 {
        1.0
    } else {
        chi_square_upper_tail_p(h_adjusted, df)
    };
    let epsilon_squared = if total_n > 1 {
        (h_adjusted / (nf - 1.0)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let eta_squared_h = ((h_adjusted - (k as f64) + 1.0) / (nf - (k as f64))).clamp(0.0, 1.0);

    Some(KruskalWallisSummary {
        schema: "calclab_kruskal_wallis_v1".to_string(),
        group_count: k,
        total_n,
        df,
        h_uncorrected,
        tie_correction_factor,
        h_adjusted,
        p_value,
        epsilon_squared,
        eta_squared_h,
        tie_groups,
        alpha,
        significant_at_alpha: p_value < alpha,
        groups: group_stats,
    })
}

/// Solves `A * X = B` for a square `m x m` matrix `A` and `m x rhs_cols` right-hand side `B`
/// via Gaussian elimination with scaled partial pivoting. Returns `None` if singular.
fn solve_linear_system_multi_rhs(
    mut a: Vec<Vec<f64>>,
    mut b: Vec<Vec<f64>>,
) -> Option<Vec<Vec<f64>>> {
    let m = a.len();
    if m == 0 || b.len() != m {
        return None;
    }
    let rhs_cols = b.first().map(|r| r.len()).unwrap_or(0);
    if rhs_cols == 0 {
        return None;
    }

    for col in 0..m {
        let mut pivot_row = col;
        let mut max_abs = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            let v = row[col].abs();
            if v > max_abs {
                max_abs = v;
                pivot_row = r;
            }
        }
        if !max_abs.is_finite() || max_abs < 1e-13 {
            return None;
        }
        if pivot_row != col {
            a.swap(col, pivot_row);
            b.swap(col, pivot_row);
        }
        let pivot = a[col][col];
        for r in (col + 1)..m {
            let factor = a[r][col] / pivot;
            a[r][col] = 0.0;
            for c in (col + 1)..m {
                a[r][c] -= factor * a[col][c];
            }
            for k in 0..rhs_cols {
                b[r][k] -= factor * b[col][k];
            }
        }
    }

    let mut x = vec![vec![0.0_f64; rhs_cols]; m];
    for r in (0..m).rev() {
        let diag = a[r][r];
        if !diag.is_finite() || diag.abs() < 1e-13 {
            return None;
        }
        for k in 0..rhs_cols {
            let mut sum = b[r][k];
            for c in (r + 1)..m {
                sum -= a[r][c] * x[c][k];
            }
            let val = sum / diag;
            if !val.is_finite() {
                return None;
            }
            x[r][k] = val;
        }
    }
    Some(x)
}

#[derive(Debug, Clone, Serialize)]
pub struct PolynomialFitSummary {
    pub degree: usize,
    pub n: usize,
    pub params_k: usize,
    /// Monomial coefficients `[c_0, c_1, ..., c_d]` such that `y_hat(x) = sum_j c_j * x^j`.
    pub coefficients: Vec<f64>,
    pub rss: f64,
    pub rmse: f64,
    pub r_squared: f64,
    pub adj_r_squared: f64,
    pub aic: f64,
    pub aicc: Option<f64>,
    pub bic: f64,
    pub loocv_rmse: Option<f64>,
    pub max_leverage: f64,
}

impl PolynomialFitSummary {
    pub fn evaluate(&self, x: f64) -> f64 {
        // Horner's method for numerical stability
        let mut acc = 0.0_f64;
        for &c in self.coefficients.iter().rev() {
            acc = acc * x + c;
        }
        acc
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PolynomialModelSelectionReport {
    pub schema: String,
    pub n: usize,
    pub max_degree_tested: usize,
    pub best_degree_aicc: usize,
    pub best_degree_bic: usize,
    pub best_degree_loocv: Option<usize>,
    pub models: Vec<PolynomialFitSummary>,
}

impl PolynomialModelSelectionReport {
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn to_csv(&self) -> String {
        let mut out = String::from(
            "degree,n,params_k,rss,rmse,r_squared,adj_r_squared,aic,aicc,bic,loocv_rmse,max_leverage,coefficients\n",
        );
        for m in &self.models {
            let aicc_s = m
                .aicc
                .map(|v| format!("{v:.6}"))
                .unwrap_or_else(|| "NA".to_string());
            let loo_s = m
                .loocv_rmse
                .map(|v| format!("{v:.8}"))
                .unwrap_or_else(|| "NA".to_string());
            let coeff_s = m
                .coefficients
                .iter()
                .map(|c| format!("{c:.6}"))
                .collect::<Vec<_>>()
                .join(";");
            out.push_str(&format!(
                "{},{},{},{:.8e},{:.8},{:.8},{:.8},{:.6},{},{:.6},{},{:.6},\"{}\"\n",
                m.degree,
                m.n,
                m.params_k,
                m.rss,
                m.rmse,
                m.r_squared,
                m.adj_r_squared,
                m.aic,
                aicc_s,
                m.bic,
                loo_s,
                m.max_leverage,
                coeff_s,
            ));
        }
        out
    }
}

/// Fits a degree-`d` (`1 <= d <= 5`) ordinary least-squares polynomial to `(x, y)` points using a
/// centered-and-scaled design basis `z = (x - mean_x) / sd_x`, recovers exact monomial coefficients
/// `[c_0, ..., c_d]` via binomial expansion, and computes `R^2`, adjusted `R^2`, `AIC`, Hurvich-Tsai
/// `AICc`, `BIC`, and exact leverage-based leave-one-out cross-validation `LOOCV RMSE` (PRESS).
pub fn fit_polynomial_regression(
    points: &[[f64; 2]],
    degree: usize,
) -> Option<PolynomialFitSummary> {
    if degree == 0 || degree > 5 {
        return None;
    }
    let clean: Vec<[f64; 2]> = points
        .iter()
        .copied()
        .filter(|p| p[0].is_finite() && p[1].is_finite())
        .collect();
    let n = clean.len();
    let m = degree + 1;
    if n <= m {
        return None;
    }

    let nf = n as f64;
    let mean_x = clean.iter().map(|p| p[0]).sum::<f64>() / nf;
    let mean_y = clean.iter().map(|p| p[1]).sum::<f64>() / nf;
    let var_x = clean.iter().map(|p| (p[0] - mean_x).powi(2)).sum::<f64>() / nf;
    if var_x <= 1e-24 {
        return None;
    }
    let scale_x = var_x.sqrt();

    let mut design: Vec<Vec<f64>> = Vec::with_capacity(n);
    for p in &clean {
        let z = (p[0] - mean_x) / scale_x;
        let mut row = Vec::with_capacity(m);
        let mut zp = 1.0_f64;
        for _ in 0..m {
            row.push(zp);
            zp *= z;
        }
        design.push(row);
    }

    let mut xtx = vec![vec![0.0_f64; m]; m];
    // Augmented RHS: col 0 is X^T y, cols 1..=m are the m x m identity for exact (X^T X)^{-1}
    let mut rhs = vec![vec![0.0_f64; m + 1]; m];
    for i in 0..m {
        rhs[i][i + 1] = 1.0;
    }
    for (row, p) in design.iter().zip(clean.iter()) {
        let y = p[1];
        for i in 0..m {
            rhs[i][0] += row[i] * y;
            for j in 0..m {
                xtx[i][j] += row[i] * row[j];
            }
        }
    }

    let sol = solve_linear_system_multi_rhs(xtx, rhs)?;
    let beta_scaled: Vec<f64> = (0..m).map(|i| sol[i][0]).collect();

    // Recover unscaled monomial coefficients c_k from sum_j beta_j * ((x - mean_x)/scale_x)^j
    let mut binom = vec![vec![0.0_f64; m]; m];
    for j in 0..m {
        binom[j][0] = 1.0;
        for k in 1..=j {
            binom[j][k] = binom[j - 1][k - 1] + binom[j - 1][k];
        }
    }
    let mut coefficients = vec![0.0_f64; m];
    for (j, &bj) in beta_scaled.iter().enumerate() {
        let inv_scale = scale_x.powi(-(j as i32));
        for (k, c_k) in coefficients.iter_mut().enumerate().take(j + 1) {
            let shift_pow = (-mean_x).powi((j - k) as i32);
            *c_k += bj * inv_scale * binom[j][k] * shift_pow;
        }
    }

    let mut rss = 0.0_f64;
    let mut tss = 0.0_f64;
    let mut press = 0.0_f64;
    let mut press_valid = true;
    let mut max_leverage = 0.0_f64;

    for (row, p) in design.iter().zip(clean.iter()) {
        let mut y_hat = 0.0_f64;
        for (j, &bj) in beta_scaled.iter().enumerate() {
            y_hat += bj * row[j];
        }
        let resid = p[1] - y_hat;
        rss += resid * resid;
        let dy = p[1] - mean_y;
        tss += dy * dy;

        // Hat-matrix diagonal h_ii = row^T * (X^T X)^{-1} * row
        let mut h_ii = 0.0_f64;
        for i in 0..m {
            let mut tmp = 0.0_f64;
            for j in 0..m {
                tmp += sol[i][j + 1] * row[j];
            }
            h_ii += row[i] * tmp;
        }
        h_ii = h_ii.clamp(0.0, 1.0);
        if h_ii > max_leverage {
            max_leverage = h_ii;
        }
        if 1.0 - h_ii > 1e-9 {
            let loo_err = resid / (1.0 - h_ii);
            press += loo_err * loo_err;
        } else {
            press_valid = false;
        }
    }

    let rmse = (rss / nf).sqrt();
    let r_squared = if tss > 1e-24 {
        (1.0 - rss / tss).clamp(0.0, 1.0)
    } else if rss <= 1e-24 {
        1.0
    } else {
        0.0
    };
    let df_resid = (n - m) as f64;
    let adj_r_squared = if tss > 1e-24 && df_resid > 0.0 {
        1.0 - (1.0 - r_squared) * ((nf - 1.0) / df_resid)
    } else {
        r_squared
    };

    // Gaussian log-likelihood parameter count p = (degree + 1) coefficients + 1 variance parameter
    let params_k = m + 1;
    let pf = params_k as f64;
    let mse_floor = (rss / nf).max(1e-30);
    let aic = nf * mse_floor.ln() + 2.0 * pf;
    let aicc = if n > params_k + 1 {
        Some(aic + (2.0 * pf * (pf + 1.0)) / (nf - pf - 1.0))
    } else {
        None
    };
    let bic = nf * mse_floor.ln() + pf * nf.ln();
    let loocv_rmse = if press_valid {
        Some((press / nf).sqrt())
    } else {
        None
    };

    Some(PolynomialFitSummary {
        degree,
        n,
        params_k,
        coefficients,
        rss,
        rmse,
        r_squared,
        adj_r_squared,
        aic,
        aicc,
        bic,
        loocv_rmse,
        max_leverage,
    })
}

/// Evaluates nested OLS polynomial models from degree `1` up to `min(max_degree, 5, n - 2)` and
/// selects optimal model complexity via Hurvich-Tsai `AICc` (falling back to `AIC`), `BIC`, and
/// exact leverage-based leave-one-out cross-validation (`LOOCV RMSE`).
pub fn benchmark_polynomial_models(
    points: &[[f64; 2]],
    max_degree: usize,
) -> Option<PolynomialModelSelectionReport> {
    let clean: Vec<[f64; 2]> = points
        .iter()
        .copied()
        .filter(|p| p[0].is_finite() && p[1].is_finite())
        .collect();
    let n = clean.len();
    if n < 3 {
        return None;
    }
    let cap = max_degree.clamp(1, 5).min(n - 2);
    let mut models = Vec::with_capacity(cap);
    for deg in 1..=cap {
        if let Some(fit) = fit_polynomial_regression(&clean, deg) {
            models.push(fit);
        }
    }
    if models.is_empty() {
        return None;
    }

    let has_any_aicc = models.iter().any(|m| m.aicc.is_some());
    let best_degree_aicc = if has_any_aicc {
        models
            .iter()
            .filter_map(|m| m.aicc.map(|v| (m.degree, v)))
            .min_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)))
            .map(|(deg, _)| deg)
            .unwrap_or(1)
    } else {
        models
            .iter()
            .min_by(|a, b| a.aic.total_cmp(&b.aic).then_with(|| a.degree.cmp(&b.degree)))
            .map(|m| m.degree)
            .unwrap_or(1)
    };

    let best_degree_bic = models
        .iter()
        .min_by(|a, b| a.bic.total_cmp(&b.bic).then_with(|| a.degree.cmp(&b.degree)))
        .map(|m| m.degree)
        .unwrap_or(1);

    let best_degree_loocv = models
        .iter()
        .filter_map(|m| m.loocv_rmse.map(|v| (m.degree, v)))
        .min_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)))
        .map(|(deg, _)| deg);

    let max_degree_tested = models.last().map(|m| m.degree).unwrap_or(1);

    Some(PolynomialModelSelectionReport {
        schema: "calclab_poly_model_selection_v1".to_string(),
        n,
        max_degree_tested,
        best_degree_aicc,
        best_degree_bic,
        best_degree_loocv,
        models,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lanczos_ln_factorial_matches_exact_small_and_large_n() {
        let mut exact_sum = 0.0_f64;
        for k in 0..=20_u32 {
            if k >= 2 {
                exact_sum += (k as f64).ln();
            }
            let approx = ln_factorial(k);
            let err = (approx - exact_sum).abs();
            assert!(
                err < 1e-13,
                "ln_factorial({k}) error too large: approx={approx}, exact={exact_sum}, err={err}"
            );
        }

        // Reflection identity: Gamma(0.5) = sqrt(pi)
        let g_half = ln_gamma(0.5);
        assert!((g_half - 0.5 * PI.ln()).abs() < 1e-14);

        // Large n checked against high-order Stirling asymptotic expansion
        for &n in &[1_000_u32, 100_000_u32] {
            let nf = n as f64;
            let stirling = nf * nf.ln() - nf
                + 0.5 * (2.0 * PI * nf).ln()
                + 1.0 / (12.0 * nf)
                - 1.0 / (360.0 * nf.powi(3));
            let approx = ln_factorial(n);
            let rel_err = (approx - stirling).abs() / stirling;
            assert!(
                rel_err < 1e-14,
                "ln_factorial({n}) rel_err={rel_err} (approx={approx}, stirling={stirling})"
            );
        }

        // PMF base case sanity
        assert!((poisson_pmf(0, 2.5) - (-2.5_f64).exp()).abs() < 1e-15);
    }

    #[test]
    fn fit_ols_linear_filters_non_finite_and_guards_n_le_2() {
        assert!(fit_ols_linear(&[]).is_none());
        assert!(fit_ols_linear(&[[0.0, 1.0]]).is_none());
        // Exactly 2 finite points -> df = n - 2 = 0 -> must return None
        assert!(fit_ols_linear(&[[0.0, 1.0], [1.0, 3.0]]).is_none());

        // Non-finite points leaving <= 2 finite points -> None
        assert!(fit_ols_linear(&[
            [0.0, 1.0],
            [1.0, 3.0],
            [f64::NAN, 5.0],
            [2.0, f64::INFINITY],
        ])
        .is_none());

        // Non-finite points filtered cleanly when >= 3 finite points remain
        let fit = fit_ols_linear(&[
            [0.0, 1.0],
            [f64::NAN, 99.0],
            [1.0, 3.0],
            [3.0, f64::NEG_INFINITY],
            [2.0, 5.0],
        ])
        .expect("3 finite collinear points produce exact OLS fit");
        assert_eq!(fit.n, 3);
        assert!((fit.slope - 2.0).abs() < 1e-12);
        assert!((fit.intercept - 1.0).abs() < 1e-12);
        assert!((fit.r_squared - 1.0).abs() < 1e-12);
        assert!(fit.residual_std_err < 1e-12);

        // Collinear vertical x points -> None
        assert!(fit_ols_linear(&[[1.0, 1.0], [1.0, 2.0], [1.0, 3.0]]).is_none());
    }

    #[test]
    fn ols_inference_computes_exact_slope_se_ci95_and_durbin_watson() {
        // Points: (1, 2), (2, 3), (3, 5), (4, 4), (5, 6)
        // mean_x = 3, mean_y = 4, Sxx = 10, Sxy = 9 => slope = 0.9, intercept = 1.3
        // residuals = [-0.2, -0.1, +1.0, -0.9, +0.2] => SSE = 1.90, df = 3
        // SE_resid = sqrt(1.90 / 3), SE_slope = sqrt(1.90 / 30)
        let pts = [[1.0, 2.0], [2.0, 3.0], [3.0, 5.0], [4.0, 4.0], [5.0, 6.0]];
        let fit = fit_ols_linear(&pts).expect("valid 5-point OLS fit");
        assert_eq!(fit.df, 3);
        assert!((fit.slope - 0.9).abs() < 1e-12);
        assert!((fit.intercept - 1.3).abs() < 1e-12);
        let expected_se_slope = (1.90_f64 / 30.0).sqrt();
        assert!((fit.slope_std_err - expected_se_slope).abs() < 1e-12);
        assert!((fit.t_statistic - (0.9 / expected_se_slope)).abs() < 1e-10);
        let t95 = student_t_crit_95(3);
        assert!((fit.slope_ci95_low - (0.9 - t95 * expected_se_slope)).abs() < 1e-12);
        assert!((fit.slope_ci95_high - (0.9 + t95 * expected_se_slope)).abs() < 1e-12);
        // sum (e_i - e_{i-1})^2 = (0.1)^2 + (1.1)^2 + (-1.9)^2 + (1.1)^2 = 6.04 => DW = 6.04 / 1.90
        assert!((fit.durbin_watson - (6.04 / 1.90)).abs() < 1e-12);
        assert!((fit.f_statistic - fit.t_statistic * fit.t_statistic).abs() < 1e-9);
        assert!(fit.slope_p_value > 0.01 && fit.slope_p_value < 0.05);
        assert!((student_t_crit_95(120) - 1.98).abs() < 0.01);
    }

    #[test]
    fn student_t_p_value_and_normal_quantile_invert_exact_critical_values() {
        for df in [1_usize, 3, 10, 30] {
            let tc = student_t_crit_95(df);
            let p = student_t_two_tailed_p(tc, df);
            assert!(
                (p - 0.05).abs() < 1e-6,
                "Expected two-tailed p=0.05 at df={df}, t={tc}, got {p}"
            );
        }
        assert!((student_t_two_tailed_p(0.0, 5) - 1.0).abs() < 1e-12);

        for &prob in &[0.001, 0.025, 0.1, 0.5, 0.9, 0.975, 0.999] {
            let z = normal_quantile(prob);
            let back = normal_cdf(z, 0.0, 1.0);
            assert!(
                (back - prob).abs() < 2e-7,
                "normal_cdf(normal_quantile({prob})) = {back}"
            );
        }
        assert!(normal_quantile(0.0).is_infinite() && normal_quantile(0.0).is_sign_negative());
        assert!(normal_quantile(1.0).is_infinite() && normal_quantile(1.0).is_sign_positive());
        assert!(normal_quantile(-0.1).is_nan());
    }

    #[test]
    fn regularized_gamma_and_chi_square_match_analytical_identities() {
        // For df = 2, Chi^2_2 is Exp(rate=0.5), so P(Chi^2_2 >= x) = exp(-x / 2) exactly.
        for &x in &[0.2, 1.0, 3.5, 9.21034, 18.0] {
            let p = chi_square_upper_tail_p(x, 2);
            let exact = (-0.5 * x).exp();
            assert!(
                (p - exact).abs() < 1e-12,
                "chi_square_upper_tail_p({x}, 2)={p} vs exact={exact}"
            );
        }
        // Fair-die Pearson Chi-Square goodness-of-fit sanity
        let gof = goodness_of_fit_chi_square(
            &[10.0, 10.0, 10.0, 10.0, 10.0, 10.0],
            &[10.0, 10.0, 10.0, 10.0, 10.0, 10.0],
        )
        .expect("exact uniform fit");
        assert_eq!(gof.df, 5);
        assert!((gof.chi_square - 0.0).abs() < 1e-12);
        assert!((gof.p_value - 1.0).abs() < 1e-12);
    }

    #[test]
    fn two_sample_welch_inference_computes_exact_t_df_ci_and_hedges_g() {
        let a = [12.1, 13.4, 12.8, 14.0, 13.2, 12.9];
        let b = [10.2, 9.8, 10.5, 11.1, 10.0, 10.4];
        let res = run_two_sample_inference(&a, &b, 0.05).expect("valid Welch test");
        assert_eq!(res.n_a, 6);
        assert_eq!(res.n_b, 6);
        assert!(res.diff_mean > 2.5);
        assert!(res.t_welch > 7.0);
        assert!(res.df_welch > 8.0 && res.df_welch <= 10.0);
        assert!(res.p_value_welch < 1e-4);
        assert!(res.ci_low > 0.0 && res.ci_low < res.diff_mean && res.ci_high > res.diff_mean);
        assert!(res.cohens_d > 3.0 && res.hedges_g < res.cohens_d && res.hedges_g > 2.5);
        assert!(res.achieved_power_approx > 0.99);
        assert!(res.to_csv().contains("n_a,n_b,mean_a"));

        // Insufficient sample guard
        assert!(run_two_sample_inference(&[1.0], &[2.0, 3.0], 0.05).is_none());
    }

    #[test]
    fn f_distribution_and_one_way_anova_compute_exact_f_p_eta_omega() {
        // Known check: F(2, 12) = 3.88529 has upper-tail p = 0.05
        let p_crit = f_upper_tail_p(3.8852938, 2.0, 12.0);
        assert!((p_crit - 0.05).abs() < 1e-4, "got p={p_crit}");
        assert!((f_upper_tail_p(0.0, 2.0, 12.0) - 1.0).abs() < 1e-12);

        let g1 = [10.0, 11.0, 12.0, 11.5, 10.5];
        let g2 = [14.0, 15.0, 14.5, 13.5, 15.5];
        let g3 = [18.0, 19.0, 18.5, 17.5, 19.5];
        let res = run_one_way_anova(&[&g1, &g2, &g3], 0.05).expect("valid 3-group ANOVA");
        assert_eq!(res.group_count, 3);
        assert_eq!(res.total_n, 15);
        assert_eq!(res.df_between, 2);
        assert_eq!(res.df_within, 12);
        assert!(res.f_stat > 90.0);
        assert!(res.p_value < 1e-7);
        assert!(res.eta_squared > 0.90 && res.eta_squared <= 1.0);
        assert!(res.omega_squared > 0.88 && res.omega_squared < res.eta_squared);
        assert!(res.significant_at_alpha);
        assert!(res.to_csv().contains("group_count,total_n,grand_mean"));

        // Guard: fewer than 2 groups or df_within == 0 returns None
        assert!(run_one_way_anova(&[&g1], 0.05).is_none());
        assert!(run_one_way_anova(&[&[1.0], &[2.0]], 0.05).is_none());
    }

    #[test]
    fn mann_whitney_u_and_spearman_rank_handle_separation_and_ties() {
        let a = [10.0, 11.0, 12.0, 13.0, 14.0, 15.0];
        let b = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mw = run_mann_whitney_u(&a, &b, 0.05).expect("valid Mann-Whitney U");
        assert_eq!(mw.u_min, 0.0);
        assert!((mw.u_a - 36.0).abs() < 1e-12);
        assert!((mw.cliff_delta - 1.0).abs() < 1e-12);
        assert!(mw.p_value_two_tailed < 0.01);
        assert!(mw.significant_at_alpha);
        assert!(mw.to_csv().contains("u_min,tie_groups,z_stat"));

        // Identical groups with ties -> p = 1.0, cliff_delta = 0.0
        let tied = run_mann_whitney_u(&[5.0, 5.0, 7.0, 7.0], &[5.0, 5.0, 7.0, 7.0], 0.05)
            .expect("tied Mann-Whitney U");
        assert_eq!(tied.tie_groups, 2);
        assert!(tied.cliff_delta.abs() < 1e-12);
        assert!((tied.p_value_two_tailed - 1.0).abs() < 1e-12);

        // Monotonic nonlinear y = x^3 -> Spearman rho = 1.0
        let xs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let ys = [1.0, 8.0, 27.0, 64.0, 125.0, 216.0];
        let sp = compute_spearman_rank_correlation(&xs, &ys).expect("monotone Spearman");
        assert!((sp.rho - 1.0).abs() < 1e-12);
        assert!(sp.p_value_two_tailed < 1e-6);
        assert!(sp.to_csv().contains("n,rho,t_stat,df"));

        // Reversed -> Spearman rho = -1.0
        let yr = [216.0, 125.0, 64.0, 27.0, 8.0, 1.0];
        let spr = compute_spearman_rank_correlation(&xs, &yr).expect("reversed Spearman");
        assert!((spr.rho + 1.0).abs() < 1e-12);
    }

    #[test]
    fn kruskal_wallis_handles_separation_ties_and_guards() {
        let g1 = [1.0, 2.0, 3.0, 4.0, 5.0];
        let g2 = [10.0, 11.0, 12.0, 13.0, 14.0];
        let g3 = [20.0, 21.0, 22.0, 23.0, 24.0];
        let kw = run_kruskal_wallis(&[&g1, &g2, &g3], 0.05).expect("valid 3-group Kruskal-Wallis");
        assert_eq!(kw.group_count, 3);
        assert_eq!(kw.total_n, 15);
        assert_eq!(kw.df, 2);
        assert!((kw.tie_correction_factor - 1.0).abs() < 1e-12);
        assert!(kw.h_adjusted > 12.0);
        assert!(kw.p_value < 0.005);
        assert!(kw.significant_at_alpha);
        assert!(kw.epsilon_squared > 0.85 && kw.epsilon_squared <= 1.0);
        assert!(kw.eta_squared_h > 0.80 && kw.eta_squared_h <= 1.0);
        assert!((kw.groups[0].median - 3.0).abs() < 1e-12);
        assert!(kw.to_csv().contains("h_adjusted,p_value,epsilon_squared"));

        // Identical tied groups -> H = 0, p = 1.0
        let tied = run_kruskal_wallis(&[&[5.0, 5.0, 5.0], &[5.0, 5.0, 5.0]], 0.05)
            .expect("all-tied Kruskal-Wallis");
        assert_eq!(tied.h_adjusted, 0.0);
        assert!((tied.p_value - 1.0).abs() < 1e-12);

        // Guards
        assert!(run_kruskal_wallis(&[&g1], 0.05).is_none());
        assert!(run_kruskal_wallis(&[&[1.0], &[2.0]], 0.05).is_none());
    }

    #[test]
    fn polynomial_regression_and_model_selection_recover_true_degree_and_exact_loocv() {
        // Exact quadratic: y = 2.0 - 1.5*x + 0.75*x^2
        let exact_pts: Vec<[f64; 2]> = (-4..=4)
            .map(|k| {
                let x = k as f64;
                [x, 2.0 - 1.5 * x + 0.75 * x * x]
            })
            .collect();
        let fit2 = fit_polynomial_regression(&exact_pts, 2).expect("exact quadratic fit");
        assert_eq!(fit2.coefficients.len(), 3);
        assert!((fit2.coefficients[0] - 2.0).abs() < 1e-10);
        assert!((fit2.coefficients[1] + 1.5).abs() < 1e-10);
        assert!((fit2.coefficients[2] - 0.75).abs() < 1e-10);
        assert!(fit2.rmse < 1e-10);
        assert!((fit2.r_squared - 1.0).abs() < 1e-12);
        assert!((fit2.evaluate(3.0) - (2.0 - 4.5 + 6.75)).abs() < 1e-10);

        // Noisy quadratic: y = 1.0 + 0.5*x + 1.2*x^2 + small alternating perturbation
        let noise = [0.06, -0.05, 0.04, -0.07, 0.05, -0.04, 0.06, -0.05, 0.03, -0.06, 0.05, -0.02];
        let noisy_pts: Vec<[f64; 2]> = noise
            .iter()
            .enumerate()
            .map(|(i, &eps)| {
                let x = -3.0 + 0.55 * (i as f64);
                [x, 1.0 + 0.5 * x + 1.2 * x * x + eps]
            })
            .collect();
        let sel = benchmark_polynomial_models(&noisy_pts, 5).expect("poly model selection");
        assert_eq!(sel.max_degree_tested, 5);
        assert_eq!(sel.best_degree_aicc, 2, "AICc should prefer true quadratic");
        assert_eq!(sel.best_degree_bic, 2, "BIC should prefer true quadratic");
        assert_eq!(sel.best_degree_loocv, Some(2), "LOOCV should prefer true quadratic");
        assert!(sel.to_csv().contains("degree,n,params_k,rss,rmse"));

        // Verify hat-matrix PRESS LOOCV matches brute-force leave-one-out for degree 2
        let mut brute_sse = 0.0_f64;
        for skip in 0..noisy_pts.len() {
            let sub: Vec<[f64; 2]> = noisy_pts
                .iter()
                .enumerate()
                .filter(|&(idx, _)| idx != skip)
                .map(|(_, &pt)| pt)
                .collect();
            let sub_fit = fit_polynomial_regression(&sub, 2).expect("LOO sub-fit");
            let err = noisy_pts[skip][1] - sub_fit.evaluate(noisy_pts[skip][0]);
            brute_sse += err * err;
        }
        let brute_loocv = (brute_sse / noisy_pts.len() as f64).sqrt();
        let hat_loocv = sel.models[1].loocv_rmse.expect("hat LOOCV");
        assert!(
            (hat_loocv - brute_loocv).abs() < 1e-10,
            "hat LOOCV {hat_loocv} vs brute-force {brute_loocv}"
        );

        // Small-sample guard (n=7): deg 4 & 5 have aicc=None, so AICc must pick deg 2, never deg 4/5
        let small_quad: Vec<[f64; 2]> = (-3..=3)
            .map(|k| {
                let x = k as f64;
                [x, 5.0 + 4.0 * x + 2.0 * x * x]
            })
            .collect();
        let small_sel = benchmark_polynomial_models(&small_quad, 5).expect("n=7 poly selection");
        assert_eq!(small_sel.best_degree_aicc, 2);
        assert_eq!(small_sel.best_degree_bic, 2);
        assert_eq!(small_sel.best_degree_loocv, Some(2));
    }
}
