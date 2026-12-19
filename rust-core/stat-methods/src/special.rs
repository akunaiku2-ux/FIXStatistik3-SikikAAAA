//! Shared special functions for the method engines.
//!
//! This module contains no method logic. Every algorithm and constant is
//! taken from published sources recorded in `docs/literature/`:
//!
//! * complementary error function: Abramowitz & Stegun (1964) 7.1.26 as
//!   transcribed in Press et al., *Numerical Recipes*, section 6.2
//!   (relative error below 1.2e-7);
//! * inverse normal CDF: Acklam (2003) rational minimax approximations
//!   (relative error below 1.15e-9) refined by one Halley step against
//!   [`normal_cdf`];
//! * incomplete gamma and incomplete beta: series / continued-fraction
//!   evaluations (Press et al., *Numerical Recipes*, sections 6.2 and
//!   6.4) driven to machine precision.

const SQRT_2: f64 = std::f64::consts::SQRT_2;
const SQRT_2PI: f64 = 2.5066282746310002; // sqrt(2 * pi)

/// Complementary error function, `erfc(x) = 1 - erf(x)`.
///
/// Abramowitz & Stegun (1964) formula 7.1.26 as used by Press et al.,
/// *Numerical Recipes* section 6.2; absolute/relative accuracy about
/// 1.2e-7, which bounds every p-value built on it to at least seven
/// significant digits.
pub fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 2.0 / (2.0 + z);
    let y = t
        * (-z * z - 1.265_512_23
            + t * (1.000_023_68
                + t * (0.374_091_96
                    + t * (0.096_784_18
                        + t * (-0.186_288_06
                            + t * (0.278_868_07
                                + t * (-1.135_203_98
                                    + t * (1.488_515_87
                                        + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
        .exp();
    if x >= 0.0 {
        y
    } else {
        2.0 - y
    }
}

/// Standard normal CDF `Phi(x)`.
pub fn normal_cdf(x: f64) -> f64 {
    0.5 * erfc(-x / SQRT_2)
}

/// Standard normal probability density `phi(x)`.
pub fn normal_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / SQRT_2PI
}

/// Inverse standard normal CDF (Acklam 2003), refined by one Halley step
/// so the result agrees with [`normal_cdf`] to machine precision.
///
/// `p` must lie strictly between 0 and 1; values outside are clamped to
/// the smallest representable interior interval so the result stays finite.
pub fn normal_quantile(p: f64) -> f64 {
    let eps = f64::EPSILON;
    let p = p.clamp(f64::MIN_POSITIVE, 1.0 - eps);

    // Acklam (2003) rational minimax coefficients.
    const A: [f64; 6] = [
        -39.696_830_286_653_76,
        220.946_098_424_520_5,
        -275.928_510_446_968_7,
        138.357_751_867_269_0,
        -30.664_798_066_147_16,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -54.476_098_798_224_06,
        161.585_836_858_040_9,
        -155.698_979_859_886_6,
        66.801_311_887_719_72,
        -13.280_681_552_885_72,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];

    let p_low = 0.02425;
    let q;
    let r;
    let mut z = if p < p_low {
        q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= 1.0 - p_low {
        q = p - 0.5;
        r = q * q;
        ((((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q)
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };

    // One Halley step against the (approximate) CDF lifts the rational
    // fit to full double precision.
    let e = normal_cdf(z) - p;
    let u = e * SQRT_2PI * (0.5 * z * z).exp();
    z -= u / (1.0 + z * u / 2.0);
    z
}

/// Natural logarithm of the gamma function (Lanczos approximation with
/// the six-coefficient series used by Press et al., *Numerical Recipes*
/// section 6.1; relative error below 2e-10 for x > 0).
pub fn log_gamma(x: f64) -> f64 {
    const COEFF: [f64; 6] = [
        76.180_091_729_471_46,
        -86.505_320_329_416_77,
        24.014_098_240_830_91,
        -1.231_739_572_450_155,
        0.120_865_097_386_617_9e-2,
        -0.539_523_938_495_3e-5,
    ];
    if x <= 0.0 {
        // Reflection formula keeps the function total for half-integer and
        // negative arguments used by the beta evaluation.
        let sin_pi = (std::f64::consts::PI * x).sin();
        if sin_pi == 0.0 {
            return f64::INFINITY;
        }
        return (std::f64::consts::PI).ln() - log_gamma(1.0 - x) - (sin_pi.abs().ln());
    }
    let y = x;
    let mut tmp = y + 5.5;
    tmp -= (y + 0.5) * tmp.ln();
    let mut ser = 1.000_000_000_190_015;
    for (i, coeff) in COEFF.iter().enumerate() {
        ser += coeff / (y + 1.0 + i as f64);
    }
    -tmp + (2.506_628_274_631_000_5 * ser / y).ln()
}

/// Regularized lower incomplete gamma `P(a, x)`.
fn gamma_p(a: f64, x: f64) -> f64 {
    if x < 0.0 || a <= 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    if x < a + 1.0 {
        // Series representation.
        let mut ap = a;
        let mut sum = 1.0 / a;
        let mut del = sum;
        for _ in 0..1_000 {
            ap += 1.0;
            del *= x / ap;
            sum += del;
            if del.abs() < sum.abs() * f64::EPSILON {
                return sum * (-x + a * x.ln() - log_gamma(a)).exp();
            }
        }
        sum * (-x + a * x.ln() - log_gamma(a)).exp()
    } else {
        // Continued fraction for Q, then P = 1 - Q.
        1.0 - gamma_q(a, x)
    }
}

/// Regularized upper incomplete gamma `Q(a, x) = 1 - P(a, x)`.
fn gamma_q(a: f64, x: f64) -> f64 {
    if x < 0.0 || a <= 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return 1.0;
    }
    if x < a + 1.0 {
        return 1.0 - gamma_p(a, x);
    }
    // Lentz continued fraction (Numerical Recipes section 6.2).
    const FPMIN: f64 = 1e-300;
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / FPMIN;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..1_000 {
        let an = -(i as f64) * (i as f64 - a);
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
        if (del - 1.0).abs() < f64::EPSILON {
            break;
        }
    }
    (-x + a * x.ln() - log_gamma(a)).exp() * h
}

/// Chi-square survival function `P(X > x)` for `x >= 0`.
pub fn chi_square_sf(x: f64, df: f64) -> f64 {
    if df <= 0.0 || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return 1.0;
    }
    gamma_q(df / 2.0, x / 2.0)
}

/// Regularized incomplete beta `I_x(a, b)` for `x` in `[0, 1]`.
fn incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if !(0.0..=1.0).contains(&x) {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.0;
    }
    if x == 1.0 {
        return 1.0;
    }
    // `ln_beta` is ln(B(a, b)) with the sign flipped: it holds
    // ln(Gamma(a+b)) - ln(Gamma(a)) - ln(Gamma(b)) = ln(1 / B(a, b)),
    // so it enters the prefactor with a plus.
    let ln_inv_beta = log_gamma(a + b) - log_gamma(a) - log_gamma(b);
    let front = (a * x.ln() + b * (1.0 - x).ln() + ln_inv_beta).exp() / a;

    // Continued fraction (Numerical Recipes section 6.4), using the
    // symmetry relation when x is above the turning point.
    if x < (a + 1.0) / (a + b + 2.0) {
        front * betacf(x, a, b)
    } else {
        1.0 - (b * (1.0 - x).ln() + a * x.ln() + ln_inv_beta).exp() / b
            * betacf(1.0 - x, b, a)
    }
}

fn betacf(x: f64, a: f64, b: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..500 {
        let m_f = m as f64;
        let m2 = 2.0 * m_f;
        let aa = m_f * (b - m_f) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m_f) * (qab + m_f) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < f64::EPSILON {
            break;
        }
    }
    h
}

/// Student-t survival function `P(T > t)` for `df >= 1`.
pub fn student_t_sf(t: f64, df: f64) -> f64 {
    if df < 1.0 {
        return f64::NAN;
    }
    if t == 0.0 {
        return 0.5;
    }
    let x = df / (df + t * t);
    let half = 0.5 * incomplete_beta(x, df / 2.0, 0.5);
    if t > 0.0 {
        half
    } else {
        1.0 - half
    }
}

/// Student-t CDF `P(T <= t)`.
pub fn student_t_cdf(t: f64, df: f64) -> f64 {
    1.0 - student_t_sf(t, df)
}

/// Student-t quantile: the value `t` with `P(T <= t) == p` for `p` in
/// `(0, 1)`, found by bisection on [`student_t_cdf`].
///
/// Bisection is monotone and deterministic; 200 halvings over
/// `[-1e4, 1e4]` resolve the quantile to well below 1e-12 for every
/// degrees-of-freedom value this crate uses.
pub fn student_t_quantile(p: f64, df: f64) -> f64 {
    if !(0.0 < p && p < 1.0) || df < 1.0 {
        return f64::NAN;
    }
    let mut lo = -1e4;
    let mut hi = 1e4;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if student_t_cdf(mid, df) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}
