pub const LIMBS_OF_ANY_F64: usize = 200;

/// Exact IEEE-754 binary64 decimal formatter: 17 significant digits, always
/// scientific notation, rounded once with ties to even. Never uses platform
/// printf/Display. Matches kava's exact base-10000 limb algorithm.
pub fn f64_text(bits: u64) -> String {
    let biased = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let sign = if (bits >> 63) != 0 { "-" } else { "" };
    if biased == 0x7ff {
        return if fraction == 0 {
            format!("{sign}inf")
        } else {
            "nan".to_owned()
        };
    }
    if biased == 0 && fraction == 0 {
        return format!("{sign}0.0000000000000000e+00");
    }
    let (mut mantissa, power) = if biased == 0 {
        (fraction, -1074i32)
    } else {
        (fraction | (1u64 << 52), biased - 1075)
    };
    let mut limbs = [0u32; LIMBS_OF_ANY_F64];
    let mut used = 0usize;
    while mantissa != 0 {
        limbs[used] = (mantissa % 10_000) as u32;
        mantissa /= 10_000;
        used += 1;
    }
    let factor: u32 = if power >= 0 { 2 } else { 5 };
    for _ in 0..power.unsigned_abs() {
        let mut carry = 0u32;
        for limb in &mut limbs[..used] {
            let v = *limb * factor + carry;
            *limb = v % 10_000;
            carry = v / 10_000;
        }
        if carry != 0 {
            limbs[used] = carry;
            used += 1;
        }
    }
    let mut digits = Vec::with_capacity(used * 4);
    digits.extend_from_slice(limbs[used - 1].to_string().as_bytes());
    for k in (0..used - 1).rev() {
        let v = limbs[k];
        digits.push(b'0' + ((v / 1000) % 10) as u8);
        digits.push(b'0' + ((v / 100) % 10) as u8);
        digits.push(b'0' + ((v / 10) % 10) as u8);
        digits.push(b'0' + (v % 10) as u8);
    }
    let digit = |i: usize| -> u8 { digits.get(i).map_or(0, |b| b - b'0') };
    let count = digits.len();
    let sticky = count > 18 && digits[18..].iter().any(|&b| b != b'0');
    let up = count > 17 && (digit(17) > 5 || (digit(17) == 5 && (sticky || (digit(16) & 1) == 1)));
    let mut kept = [0u8; 17];
    for (i, slot) in kept.iter_mut().enumerate() {
        *slot = digit(i);
    }
    let mut overflowed = false;
    if up {
        let mut k: isize = 16;
        while k >= 0 && kept[k as usize] == 9 {
            kept[k as usize] = 0;
            k -= 1;
        }
        if k < 0 {
            overflowed = true;
            kept[0] = 1;
        } else {
            kept[k as usize] += 1;
        }
    }
    let mut exponent = (count as i32) - 1;
    if power < 0 {
        exponent += power;
    }
    if overflowed {
        exponent += 1;
    }
    let exp_sign = if exponent < 0 { '-' } else { '+' };
    let mag = exponent.unsigned_abs();
    let mut out = String::with_capacity(28);
    out.push_str(sign);
    out.push((b'0' + kept[0]) as char);
    out.push('.');
    for &d in &kept[1..] {
        out.push((b'0' + d) as char);
    }
    out.push('e');
    out.push(exp_sign);
    if mag < 10 {
        out.push('0');
    }
    out.push_str(&mag.to_string());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_special_and_extreme_values() {
        assert_eq!(f64_text(0.0f64.to_bits()), "0.0000000000000000e+00");
        assert_eq!(f64_text((-0.0f64).to_bits()), "-0.0000000000000000e+00");
        assert_eq!(f64_text(f64::INFINITY.to_bits()), "inf");
        assert_eq!(f64_text(f64::NEG_INFINITY.to_bits()), "-inf");
        assert_eq!(f64_text(f64::NAN.to_bits()), "nan");
        assert_eq!(f64_text((-f64::NAN).to_bits()), "nan");
        assert_eq!(
            f64_text(1.00000762939453125f64.to_bits()),
            "1.0000076293945312e+00"
        );
        assert_eq!(f64_text(1e300f64.to_bits()), "1.0000000000000001e+300");
        assert_eq!(f64_text(5e-324f64.to_bits()), "4.9406564584124654e-324");
        assert_eq!(f64_text(1e-14f64.to_bits()), "1.0000000000000000e-14");
        assert_eq!(
            f64_text(1.000000000000002f64.to_bits()),
            "1.0000000000000020e+00"
        );
        assert_eq!(f64_text(f64::MAX.to_bits()), "1.7976931348623157e+308");
        assert_eq!(
            f64_text(f64::MIN_POSITIVE.to_bits()),
            "2.2250738585072014e-308"
        );
        assert_eq!(f64_text(2.0f64.sqrt().to_bits()), "1.4142135623730951e+00");
    }
}
