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

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Mat2 {
    pub a11: f64,
    pub a12: f64,
    pub a21: f64,
    pub a22: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EigenSpectrum2D {
    RealDistinct {
        lambda1: f64,
        lambda2: f64,
        vec1: [f64; 2],
        vec2: [f64; 2],
    },
    RealRepeated {
        lambda: f64,
        primary_vec: [f64; 2],
        geometric_mult: usize,
    },
    ComplexConjugate {
        real_part: f64,
        imag_part: f64,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct Mat2Diagnostics {
    pub trace: f64,
    pub det: f64,
    pub discriminant: f64,
    pub rank: usize,
    pub frobenius_norm: f64,
    pub condition_number_2: f64,
    pub spectral_radius: f64,
    pub singular_values: (f64, f64),
    pub inverse: Option<Mat2>,
    pub spectrum: EigenSpectrum2D,
    pub phase_portrait_class: &'static str,
}

impl Mat2 {
    pub const fn new(a11: f64, a12: f64, a21: f64, a22: f64) -> Self {
        Self { a11, a12, a21, a22 }
    }

    pub const fn identity() -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0)
    }

    pub fn trace(&self) -> f64 {
        self.a11 + self.a22
    }

    pub fn det(&self) -> f64 {
        self.a11 * self.a22 - self.a12 * self.a21
    }

    pub fn apply(&self, v: [f64; 2]) -> [f64; 2] {
        [
            self.a11 * v[0] + self.a12 * v[1],
            self.a21 * v[0] + self.a22 * v[1],
        ]
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        Self {
            a11: self.a11 * rhs.a11 + self.a12 * rhs.a21,
            a12: self.a11 * rhs.a12 + self.a12 * rhs.a22,
            a21: self.a21 * rhs.a11 + self.a22 * rhs.a21,
            a22: self.a21 * rhs.a12 + self.a22 * rhs.a22,
        }
    }

    pub fn transpose(&self) -> Self {
        Self::new(self.a11, self.a21, self.a12, self.a22)
    }

    pub fn inverse(&self) -> Option<Self> {
        let d = self.det();
        let (s1, s2) = self.singular_values();
        if !d.is_finite() || d == 0.0 || s1 == 0.0 || s2 <= 1e-12 * s1 {
            None
        } else {
            let inv_d = 1.0 / d;
            Some(Self::new(
                self.a22 * inv_d,
                -self.a12 * inv_d,
                -self.a21 * inv_d,
                self.a11 * inv_d,
            ))
        }
    }

    pub fn rank(&self) -> usize {
        let (s1, s2) = self.singular_values();
        if !s1.is_finite() || s1 == 0.0 {
            0
        } else if s2 > 1e-12 * s1 {
            2
        } else {
            1
        }
    }

    pub fn singular_values(&self) -> (f64, f64) {
        // Direct 2x2 SVD using (a11 +/- a22)^2 + (a21 -/+ a12)^2 via overflow-safe hypot
        // after max-entry scaling, avoiding condition-number squaring in A^T * A.
        let scale = self
            .a11
            .abs()
            .max(self.a12.abs())
            .max(self.a21.abs())
            .max(self.a22.abs());
        if !scale.is_finite() || scale == 0.0 {
            return (0.0, 0.0);
        }
        let b11 = self.a11 / scale;
        let b12 = self.a12 / scale;
        let b21 = self.a21 / scale;
        let b22 = self.a22 / scale;

        let s_plus = (b11 + b22).hypot(b21 - b12);
        let s_minus = (b11 - b22).hypot(b21 + b12);
        let s1_scaled = 0.5 * (s_plus + s_minus);
        let det_scaled = (b11 * b22 - b12 * b21).abs();
        let s2_scaled = if s1_scaled > 0.0 {
            (det_scaled / s1_scaled).min(s1_scaled)
        } else {
            0.0
        };
        (s1_scaled * scale, s2_scaled * scale)
    }

    fn eigenvector_for(&self, lambda: f64) -> [f64; 2] {
        let r1x = self.a11 - lambda;
        let r1y = self.a12;
        let r2x = self.a21;
        let r2y = self.a22 - lambda;
        let scale = (self.a11.abs() + self.a12.abs() + self.a21.abs() + self.a22.abs()).max(1e-30);
        let zero_tol = 1e-11 * scale;

        let (vx, vy) = if r1x.abs() + r1y.abs() >= r2x.abs() + r2y.abs() {
            if r1x.abs() + r1y.abs() < zero_tol {
                (1.0, 0.0)
            } else {
                (-r1y, r1x)
            }
        } else if r2x.abs() + r2y.abs() < zero_tol {
            (1.0, 0.0)
        } else {
            (-r2y, r2x)
        };

        let norm = vx.hypot(vy);
        if norm == 0.0 || !norm.is_finite() {
            [1.0, 0.0]
        } else {
            [vx / norm, vy / norm]
        }
    }

    pub fn diagnostics(&self) -> Mat2Diagnostics {
        let tr = self.trace();
        let det = self.det();
        let disc = tr * tr - 4.0 * det;
        let frob_sq = self.a11 * self.a11
            + self.a12 * self.a12
            + self.a21 * self.a21
            + self.a22 * self.a22;
        let frob = frob_sq.sqrt();
        // Scale quadratic tolerances (det, disc) by ||A||_F^2 and linear tolerances (tr, scalar check) by ||A||_F.
        let eps_sq = 1e-12 * frob_sq;
        let eps_lin = 1e-7 * frob;

        let spectrum = if disc > eps_sq {
            let root = disc.sqrt();
            let l1 = 0.5 * (tr + root);
            let l2 = 0.5 * (tr - root);
            EigenSpectrum2D::RealDistinct {
                lambda1: l1,
                lambda2: l2,
                vec1: self.eigenvector_for(l1),
                vec2: self.eigenvector_for(l2),
            }
        } else if disc < -eps_sq {
            EigenSpectrum2D::ComplexConjugate {
                real_part: 0.5 * tr,
                imag_part: 0.5 * (-disc).sqrt(),
            }
        } else {
            let l = 0.5 * tr;
            let is_scalar = (self.a11 - l).abs() <= eps_lin
                && self.a12.abs() <= eps_lin
                && self.a21.abs() <= eps_lin
                && (self.a22 - l).abs() <= eps_lin;
            EigenSpectrum2D::RealRepeated {
                lambda: l,
                primary_vec: self.eigenvector_for(l),
                geometric_mult: if is_scalar { 2 } else { 1 },
            }
        };

        let phase_portrait_class = if det < -eps_sq {
            "Saddle Point (real opposite-sign eigenvalues)"
        } else if det.abs() <= eps_sq {
            "Degenerate Line of Equilibria (det = 0)"
        } else if disc < -eps_sq {
            if tr < -eps_lin {
                "Asymptotically Stable Spiral Sink (alpha < 0)"
            } else if tr > eps_lin {
                "Unstable Spiral Source (alpha > 0)"
            } else {
                "Lyapunov Neutral Center (purely imaginary +/- i*beta)"
            }
        } else if disc > eps_sq {
            if tr < -eps_lin {
                "Asymptotically Stable Node / Sink (0 > lambda_1 > lambda_2)"
            } else {
                "Unstable Node / Source (lambda_1 > lambda_2 > 0)"
            }
        } else if tr < 0.0 {
            "Stable Star / Improper Node (repeated lambda < 0)"
        } else {
            "Unstable Star / Improper Node (repeated lambda > 0)"
        };

        let sv = self.singular_values();
        let condition_number_2 = if sv.0 > 0.0 && sv.1 > 1e-12 * sv.0 {
            sv.0 / sv.1
        } else {
            f64::INFINITY
        };
        let spectral_radius = match &spectrum {
            EigenSpectrum2D::RealDistinct {
                lambda1, lambda2, ..
            } => lambda1.abs().max(lambda2.abs()),
            EigenSpectrum2D::RealRepeated { lambda, .. } => lambda.abs(),
            EigenSpectrum2D::ComplexConjugate {
                real_part,
                imag_part,
            } => real_part.hypot(*imag_part),
        };

        Mat2Diagnostics {
            trace: tr,
            det,
            discriminant: disc,
            rank: self.rank(),
            frobenius_norm: frob,
            condition_number_2,
            spectral_radius,
            singular_values: sv,
            inverse: self.inverse(),
            spectrum,
            phase_portrait_class,
        }
    }
}

pub fn det3(m: [[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Mat3 {
    pub rows: [[f64; 3]; 3],
}

#[derive(Debug, Clone, Serialize)]
pub struct Mat3Diagnostics {
    pub schema: String,
    pub trace: f64,
    pub det: f64,
    pub rank: usize,
    pub frobenius_norm: f64,
    pub singular_values: [f64; 3],
    pub condition_number_2: f64,
    pub is_symmetric: bool,
    pub symmetric_eigenvalues: Option<[f64; 3]>,
    pub symmetric_eigenvectors: Option<[[f64; 3]; 3]>,
    pub definiteness: &'static str,
    pub inverse: Option<Mat3>,
}

impl Mat3 {
    pub const fn new(rows: [[f64; 3]; 3]) -> Self {
        Self { rows }
    }

    pub const fn identity() -> Self {
        Self {
            rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }

    pub fn trace(&self) -> f64 {
        self.rows[0][0] + self.rows[1][1] + self.rows[2][2]
    }

    pub fn det(&self) -> f64 {
        det3(self.rows)
    }

    pub fn transpose(&self) -> Self {
        let m = self.rows;
        Self::new([
            [m[0][0], m[1][0], m[2][0]],
            [m[0][1], m[1][1], m[2][1]],
            [m[0][2], m[1][2], m[2][2]],
        ])
    }

    pub fn apply(&self, v: [f64; 3]) -> [f64; 3] {
        let mut out = [0.0_f64; 3];
        for r in 0..3 {
            out[r] = self.rows[r][0] * v[0] + self.rows[r][1] * v[1] + self.rows[r][2] * v[2];
        }
        out
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        let mut out = [[0.0_f64; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                out[r][c] = self.rows[r][0] * rhs.rows[0][c]
                    + self.rows[r][1] * rhs.rows[1][c]
                    + self.rows[r][2] * rhs.rows[2][c];
            }
        }
        Self::new(out)
    }

    pub fn frobenius_norm(&self) -> f64 {
        let mut s = 0.0_f64;
        for row in &self.rows {
            for &v in row {
                s += v * v;
            }
        }
        s.sqrt()
    }

    pub fn is_symmetric(&self) -> bool {
        let scale = self.frobenius_norm().max(1.0);
        let tol = 1e-10 * scale;
        (self.rows[0][1] - self.rows[1][0]).abs() <= tol
            && (self.rows[0][2] - self.rows[2][0]).abs() <= tol
            && (self.rows[1][2] - self.rows[2][1]).abs() <= tol
    }

    pub fn inverse(&self) -> Option<Self> {
        let d = self.det();
        let sv = self.singular_values();
        if !d.is_finite() || d == 0.0 || sv[0] == 0.0 || sv[2] <= 1e-11 * sv[0] {
            return None;
        }
        let m = self.rows;
        let inv_d = 1.0 / d;
        let c00 = (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv_d;
        let c01 = -(m[0][1] * m[2][2] - m[0][2] * m[2][1]) * inv_d;
        let c02 = (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv_d;

        let c10 = -(m[1][0] * m[2][2] - m[1][2] * m[2][0]) * inv_d;
        let c11 = (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv_d;
        let c12 = -(m[0][0] * m[1][2] - m[0][2] * m[1][0]) * inv_d;

        let c20 = (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv_d;
        let c21 = -(m[0][0] * m[2][1] - m[0][1] * m[2][0]) * inv_d;
        let c22 = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv_d;

        Some(Self::new([[c00, c01, c02], [c10, c11, c12], [c20, c21, c22]]))
    }

    /// Cyclic Jacobi eigensolver for a 3x3 real symmetric matrix, returning eigenvalues sorted
    /// descending and corresponding unit eigenvectors as rows `[v0, v1, v2]`.
    fn jacobi_symmetric_eigen_raw(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
        let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        for _ in 0..48 {
            let pairs = [(0usize, 1usize), (0, 2), (1, 2)];
            let mut max_off = 0.0_f64;
            for &(p, q) in &pairs {
                let apq = a[p][q];
                max_off = max_off.max(apq.abs());
                if apq.abs() <= 1e-15 {
                    continue;
                }
                let tau = (a[q][q] - a[p][p]) / (2.0 * apq);
                let t = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;

                let app = a[p][p];
                let aqq = a[q][q];
                a[p][p] = app - t * apq;
                a[q][q] = aqq + t * apq;
                a[p][q] = 0.0;
                a[q][p] = 0.0;

                for r in 0..3 {
                    if r != p && r != q {
                        let arp = a[r][p];
                        let arq = a[r][q];
                        a[r][p] = c * arp - s * arq;
                        a[p][r] = a[r][p];
                        a[r][q] = s * arp + c * arq;
                        a[q][r] = a[r][q];
                    }
                }
                for vr in &mut v {
                    let vrp = vr[p];
                    let vrq = vr[q];
                    vr[p] = c * vrp - s * vrq;
                    vr[q] = s * vrp + c * vrq;
                }
            }
            if max_off <= 1e-14 {
                break;
            }
        }

        let mut pairs = [
            (a[0][0], [v[0][0], v[1][0], v[2][0]]),
            (a[1][1], [v[0][1], v[1][1], v[2][1]]),
            (a[2][2], [v[0][2], v[1][2], v[2][2]]),
        ];
        pairs.sort_by(|x, y| y.0.total_cmp(&x.0));
        (
            [pairs[0].0, pairs[1].0, pairs[2].0],
            [pairs[0].1, pairs[1].1, pairs[2].1],
        )
    }

    pub fn singular_values(&self) -> [f64; 3] {
        let mut scale = 0.0_f64;
        for row in &self.rows {
            for &v in row {
                if !v.is_finite() {
                    return [0.0, 0.0, 0.0];
                }
                scale = scale.max(v.abs());
            }
        }
        if scale == 0.0 {
            return [0.0, 0.0, 0.0];
        }
        let mut b = [[0.0_f64; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                b[r][c] = self.rows[r][c] / scale;
            }
        }
        let mut btb = [[0.0_f64; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                btb[i][j] = b[0][i] * b[0][j] + b[1][i] * b[1][j] + b[2][i] * b[2][j];
            }
        }
        let (eigs, _) = Self::jacobi_symmetric_eigen_raw(btb);
        [
            eigs[0].max(0.0).sqrt() * scale,
            eigs[1].max(0.0).sqrt() * scale,
            eigs[2].max(0.0).sqrt() * scale,
        ]
    }

    pub fn rank(&self) -> usize {
        let sv = self.singular_values();
        if !sv[0].is_finite() || sv[0] == 0.0 {
            return 0;
        }
        let tol = 1e-10 * sv[0];
        sv.iter().filter(|&&s| s > tol).count()
    }

    pub fn diagnostics(&self) -> Mat3Diagnostics {
        let tr = self.trace();
        let det = self.det();
        let frob = self.frobenius_norm();
        let sv = self.singular_values();
        let rank = self.rank();
        let condition_number_2 = if sv[0] > 0.0 && sv[2] > 1e-11 * sv[0] {
            sv[0] / sv[2]
        } else {
            f64::INFINITY
        };
        let is_sym = self.is_symmetric();
        let (symmetric_eigenvalues, symmetric_eigenvectors, definiteness) = if is_sym {
            let mut sym = self.rows;
            sym[0][1] = 0.5 * (sym[0][1] + sym[1][0]);
            sym[1][0] = sym[0][1];
            sym[0][2] = 0.5 * (sym[0][2] + sym[2][0]);
            sym[2][0] = sym[0][2];
            sym[1][2] = 0.5 * (sym[1][2] + sym[2][1]);
            sym[2][1] = sym[1][2];
            let (eigs, vecs) = Self::jacobi_symmetric_eigen_raw(sym);
            let tol = 1e-10 * frob.max(1.0);
            let def = if eigs[2] > tol {
                "Symmetric Positive Definite (SPD)"
            } else if eigs[2] >= -tol && eigs[0] > tol {
                "Symmetric Positive Semidefinite (PSD)"
            } else if eigs[0] < -tol {
                "Symmetric Negative Definite (SND)"
            } else if eigs[0] <= tol && eigs[2] < -tol {
                "Symmetric Negative Semidefinite (NSD)"
            } else if eigs[0].abs() <= tol && eigs[2].abs() <= tol {
                "Zero Matrix"
            } else {
                "Symmetric Indefinite"
            };
            (Some(eigs), Some(vecs), def)
        } else {
            (None, None, "Non-Symmetric")
        };

        Mat3Diagnostics {
            schema: "calclab_mat3_diagnostics_v1".to_string(),
            trace: tr,
            det,
            rank,
            frobenius_norm: frob,
            singular_values: sv,
            condition_number_2,
            is_symmetric: is_sym,
            symmetric_eigenvalues,
            symmetric_eigenvectors,
            definiteness,
            inverse: self.inverse(),
        }
    }
}

pub fn orthogonal_projection_2d(target: [f64; 2], onto: [f64; 2]) -> ([f64; 2], f64) {
    let denom = onto[0] * onto[0] + onto[1] * onto[1];
    if denom < 1e-12 {
        return ([0.0, 0.0], 0.0);
    }
    let scale = (target[0] * onto[0] + target[1] * onto[1]) / denom;
    ([scale * onto[0], scale * onto[1]], scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_scalar_matrix_scales_tolerances_by_frobenius_norm() {
        let m_pos = Mat2::new(1e-4, 0.0, 0.0, 1e-4);
        let d_pos = m_pos.diagnostics();
        assert_eq!(d_pos.rank, 2);
        assert!(d_pos.inverse.is_some());
        assert_eq!(
            d_pos.phase_portrait_class,
            "Unstable Star / Improper Node (repeated lambda > 0)"
        );
        assert!(matches!(
            d_pos.spectrum,
            EigenSpectrum2D::RealRepeated {
                lambda,
                geometric_mult: 2,
                ..
            } if (lambda - 1e-4).abs() < 1e-12
        ));
        assert!((d_pos.singular_values.0 - 1e-4).abs() < 1e-15);
        assert!((d_pos.singular_values.1 - 1e-4).abs() < 1e-15);

        let m_neg = Mat2::new(-1e-4, 0.0, 0.0, -1e-4);
        let d_neg = m_neg.diagnostics();
        assert_eq!(d_neg.rank, 2);
        assert_eq!(
            d_neg.phase_portrait_class,
            "Stable Star / Improper Node (repeated lambda < 0)"
        );

        let m_zero = Mat2::new(0.0, 0.0, 0.0, 0.0);
        let d_zero = m_zero.diagnostics();
        assert_eq!(d_zero.rank, 0);
        assert!(d_zero.inverse.is_none());
        assert_eq!(
            d_zero.phase_portrait_class,
            "Degenerate Line of Equilibria (det = 0)"
        );
    }

    #[test]
    fn direct_svd_preserves_high_condition_number_singular_values() {
        let m = Mat2::new(1.0, 0.0, 0.0, 1e-9);
        let (s1, s2) = m.singular_values();
        assert!((s1 - 1.0).abs() < 1e-15, "s1={s1}");
        assert!((s2 - 1e-9).abs() < 1e-15, "s2={s2}");
        assert_eq!(m.rank(), 2);
        assert!(m.inverse().is_some());
        let d = m.diagnostics();
        assert_eq!(
            d.phase_portrait_class,
            "Unstable Node / Source (lambda_1 > lambda_2 > 0)"
        );

        let m_big = Mat2::new(1e9, 0.0, 0.0, 1.0);
        let (b1, b2) = m_big.singular_values();
        assert!((b1 - 1e9).abs() < 1e-6, "b1={b1}");
        assert!((b2 - 1.0).abs() < 1e-12, "b2={b2}");

        // Rotated ill-conditioned matrix: R(theta) * diag(1, 1e-9) * R(phi)
        let theta = 0.6_f64;
        let phi = -0.4_f64;
        let u = Mat2::new(theta.cos(), -theta.sin(), theta.sin(), theta.cos());
        let v_t = Mat2::new(phi.cos(), -phi.sin(), phi.sin(), phi.cos());
        let rotated = u.mul(&Mat2::new(1.0, 0.0, 0.0, 1e-9)).mul(&v_t);
        let (rs1, rs2) = rotated.singular_values();
        assert!((rs1 - 1.0).abs() < 1e-12, "rs1={rs1}");
        assert!((rs2 - 1e-9).abs() < 1e-15, "rs2={rs2}");

        // Rank-1 singular matrix
        let rank1 = Mat2::new(0.8, 0.4, 0.4, 0.2);
        let (r1, r2) = rank1.singular_values();
        assert!((r1 - 1.0).abs() < 1e-12);
        assert!(r2 < 1e-12);
        assert_eq!(rank1.rank(), 1);
        assert!(rank1.inverse().is_none());
        let d_rank1 = rank1.diagnostics();
        assert!(d_rank1.condition_number_2.is_infinite());
        assert!((d_rank1.frobenius_norm - 1.0).abs() < 1e-12);
        assert!((d_rank1.spectral_radius - 1.0).abs() < 1e-12);

        // Pure rotation preserves kappa_2 = 1.0 and spectral_radius = 1.0
        let rot = Mat2::new(theta.cos(), -theta.sin(), theta.sin(), theta.cos());
        let d_rot = rot.diagnostics();
        assert!((d_rot.condition_number_2 - 1.0).abs() < 1e-12);
        assert!((d_rot.spectral_radius - 1.0).abs() < 1e-12);
        assert!((d_rot.frobenius_norm - std::f64::consts::SQRT_2).abs() < 1e-12);
    }

    #[test]
    fn mat3_jacobi_eigen_inverse_and_rank_diagnostics() {
        // Symmetric positive definite 3x3 matrix
        let a = Mat3::new([[4.0, 1.0, 1.0], [1.0, 3.0, 0.0], [1.0, 0.0, 2.0]]);
        let d = a.diagnostics();
        assert!(d.is_symmetric);
        assert_eq!(d.rank, 3);
        assert_eq!(d.definiteness, "Symmetric Positive Definite (SPD)");
        assert!((d.trace - 9.0).abs() < 1e-12);
        assert!((d.det - 19.0).abs() < 1e-12);

        let inv = d.inverse.expect("SPD matrix is invertible");
        let prod = a.mul(&inv);
        let id = Mat3::identity();
        for r in 0..3 {
            for c in 0..3 {
                assert!((prod.rows[r][c] - id.rows[r][c]).abs() < 1e-12);
            }
        }

        let eigs = d.symmetric_eigenvalues.expect("symmetric eigenvalues");
        let vecs = d.symmetric_eigenvectors.expect("symmetric eigenvectors");
        assert!((eigs[0] + eigs[1] + eigs[2] - d.trace).abs() < 1e-11);
        assert!((eigs[0] * eigs[1] * eigs[2] - d.det).abs() < 1e-10);
        for k in 0..3 {
            let av = a.apply(vecs[k]);
            for j in 0..3 {
                assert!((av[j] - eigs[k] * vecs[k][j]).abs() < 1e-10);
            }
        }

        // Rank-2 singular matrix
        let sing = Mat3::new([[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 1.0, 1.0]]);
        let ds = sing.diagnostics();
        assert_eq!(ds.rank, 2);
        assert!(ds.inverse.is_none());
        assert!(ds.condition_number_2.is_infinite());
    }
}
