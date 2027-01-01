use crate::leb::{
    call, encode_func_body, i32_const, i32_store, i32_store8, i64_const, leb_u32, local_get,
    local_set, VAL_I32, VAL_I64, VOID,
};
use crate::routines::{
    i32_load, F64_DIGITS_ADDR, F64_LIMBS_ADDR, F64_OUT_ADDR, FN_ALLOC_STRING, FN_FORMAT_F64,
    FN_WRITE_BYTES, IOVEC_ADDR, LIT_INF, LIT_NAN, LIT_NEG_INF, LIT_NEG_ZERO, LIT_NL, LIT_ZERO,
};

fn i32_load8_u(code: &mut Vec<u8>, offset: u32) {
    code.push(0x2d);
    leb_u32(code, 0);
    leb_u32(code, offset);
}

fn emit_store_span_and_return(code: &mut Vec<u8>, ptr: u32, len: u32) {
    i32_const(code, IOVEC_ADDR);
    i32_const(code, ptr);
    i32_store(code, 0);
    i32_const(code, IOVEC_ADDR);
    i32_const(code, len);
    i32_store(code, 4);
    code.push(0x0f); // return
}

/// Formats an IEEE-754 `f64` (`param 0: bits: i64`) into static memory and
/// stores `(ptr, len)` at `(IOVEC_ADDR, IOVEC_ADDR + 4)`.
pub(crate) fn build_format_f64() -> Vec<u8> {
    // param: 0 bits (i64)
    const BITS: u32 = 0;
    // i32 locals (1..18 = 18 locals):
    const SIGN: u32 = 1;
    const BIASED: u32 = 2;
    const POWER: u32 = 3;
    const USED: u32 = 4;
    const FACTOR: u32 = 5;
    const I: u32 = 6;
    const K: u32 = 7;
    const CARRY: u32 = 8;
    const V: u32 = 9;
    const COUNT: u32 = 10;
    const STICKY: u32 = 11;
    const UP: u32 = 12;
    const OVERFLOWED: u32 = 13;
    const EXPONENT: u32 = 14;
    const MAG: u32 = 15;
    const POS: u32 = 16;
    const LIMB: u32 = 17;
    const D16: u32 = 18;
    // i64 locals (19..20 = 2 locals):
    const FRAC: u32 = 19;
    const MANT: u32 = 20;

    let mut c = Vec::new();
    // sign = bits >> 63
    local_get(&mut c, BITS);
    i64_const(&mut c, 63);
    c.push(0x88); // i64.shr_u
    c.push(0xa7); // wrap
    local_set(&mut c, SIGN);

    // biased = (bits >> 52) & 0x7ff
    local_get(&mut c, BITS);
    i64_const(&mut c, 52);
    c.push(0x88);
    i64_const(&mut c, 0x7ff);
    c.push(0x83); // and
    c.push(0xa7);
    local_set(&mut c, BIASED);

    // frac = bits & 0x000f_ffff_ffff_ffff
    local_get(&mut c, BITS);
    i64_const(&mut c, 0x000f_ffff_ffff_ffff);
    c.push(0x83);
    local_set(&mut c, FRAC);

    // if biased == 0x7ff
    local_get(&mut c, BIASED);
    i32_const(&mut c, 0x7ff);
    c.push(0x46);
    c.push(0x04);
    c.push(VOID);
    local_get(&mut c, FRAC);
    i64_const(&mut c, 0);
    c.push(0x52); // ne
    c.push(0x04);
    c.push(VOID);
    emit_store_span_and_return(&mut c, LIT_NAN, 3);
    c.push(0x0b);
    local_get(&mut c, SIGN);
    c.push(0x04);
    c.push(VOID);
    emit_store_span_and_return(&mut c, LIT_NEG_INF, 4);
    c.push(0x0b);
    emit_store_span_and_return(&mut c, LIT_INF, 3);
    c.push(0x0b);

    // if biased == 0 && frac == 0
    local_get(&mut c, BIASED);
    c.push(0x45); // eqz
    local_get(&mut c, FRAC);
    c.push(0x50); // i64.eqz
    c.push(0x71); // i32.and
    c.push(0x04);
    c.push(VOID);
    local_get(&mut c, SIGN);
    c.push(0x04);
    c.push(VOID);
    emit_store_span_and_return(&mut c, LIT_NEG_ZERO, 23);
    c.push(0x0b);
    emit_store_span_and_return(&mut c, LIT_ZERO, 22);
    c.push(0x0b);

    // if biased == 0 { mant = frac; power = -1074 } else { mant = frac | (1<<52); power = biased - 1075 }
    local_get(&mut c, BIASED);
    c.push(0x45);
    c.push(0x04);
    c.push(VOID);
    local_get(&mut c, FRAC);
    local_set(&mut c, MANT);
    i32_const(&mut c, (-1074i32) as u32);
    local_set(&mut c, POWER);
    c.push(0x05);
    local_get(&mut c, FRAC);
    i64_const(&mut c, 1i64 << 52);
    c.push(0x84); // or
    local_set(&mut c, MANT);
    local_get(&mut c, BIASED);
    i32_const(&mut c, 1075);
    c.push(0x6b); // sub
    local_set(&mut c, POWER);
    c.push(0x0b);

    // convert mant into base-10000 limbs
    i32_const(&mut c, 0);
    local_set(&mut c, USED);
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, MANT);
    c.push(0x50);
    c.push(0x0d);
    leb_u32(&mut c, 1);
    i32_const(&mut c, F64_LIMBS_ADDR);
    local_get(&mut c, USED);
    i32_const(&mut c, 4);
    c.push(0x6c);
    c.push(0x6a);
    local_get(&mut c, MANT);
    i64_const(&mut c, 10_000);
    c.push(0x82); // rem_u
    c.push(0xa7);
    i32_store(&mut c, 0);
    local_get(&mut c, MANT);
    i64_const(&mut c, 10_000);
    c.push(0x80); // div_u
    local_set(&mut c, MANT);
    local_get(&mut c, USED);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, USED);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);

    // factor = if power >= 0 { 2 } else { 5 }, count = abs(power)
    local_get(&mut c, POWER);
    i32_const(&mut c, 0);
    c.push(0x4e); // ge_s
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, 2);
    local_set(&mut c, FACTOR);
    local_get(&mut c, POWER);
    local_set(&mut c, COUNT);
    c.push(0x05);
    i32_const(&mut c, 5);
    local_set(&mut c, FACTOR);
    i32_const(&mut c, 0);
    local_get(&mut c, POWER);
    c.push(0x6b);
    local_set(&mut c, COUNT);
    c.push(0x0b);

    // Batch up to 2^13 = 8192 or 5^5 = 3125 per pass (max v = 9999*8192+8191 = 81_919_999,
    // carry <= 8191 < 10_000, fitting in one base-10_000 limb). Reuse `I` for step_factor.
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, COUNT);
    c.push(0x45); // i32.eqz
    c.push(0x0d);
    leb_u32(&mut c, 1);

    // Choose step_factor in I and decrement COUNT.
    local_get(&mut c, FACTOR);
    i32_const(&mut c, 2);
    c.push(0x46); // eq
    c.push(0x04);
    c.push(VOID);
    local_get(&mut c, COUNT);
    i32_const(&mut c, 13);
    c.push(0x4f); // ge_u
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, 8192);
    local_set(&mut c, I);
    local_get(&mut c, COUNT);
    i32_const(&mut c, 13);
    c.push(0x6b);
    local_set(&mut c, COUNT);
    c.push(0x05);
    i32_const(&mut c, 2);
    local_set(&mut c, I);
    local_get(&mut c, COUNT);
    i32_const(&mut c, 1);
    c.push(0x6b);
    local_set(&mut c, COUNT);
    c.push(0x0b);
    c.push(0x05);
    local_get(&mut c, COUNT);
    i32_const(&mut c, 5);
    c.push(0x4f); // ge_u
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, 3125);
    local_set(&mut c, I);
    local_get(&mut c, COUNT);
    i32_const(&mut c, 5);
    c.push(0x6b);
    local_set(&mut c, COUNT);
    c.push(0x05);
    i32_const(&mut c, 5);
    local_set(&mut c, I);
    local_get(&mut c, COUNT);
    i32_const(&mut c, 1);
    c.push(0x6b);
    local_set(&mut c, COUNT);
    c.push(0x0b);
    c.push(0x0b);

    i32_const(&mut c, 0);
    local_set(&mut c, CARRY);
    i32_const(&mut c, 0);
    local_set(&mut c, K);
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, K);
    local_get(&mut c, USED);
    c.push(0x4f);
    c.push(0x0d);
    leb_u32(&mut c, 1);
    // v = limbs[k] * step_factor + carry
    i32_const(&mut c, F64_LIMBS_ADDR);
    local_get(&mut c, K);
    i32_const(&mut c, 4);
    c.push(0x6c);
    c.push(0x6a);
    i32_load(&mut c, 0);
    local_get(&mut c, I);
    c.push(0x6c);
    local_get(&mut c, CARRY);
    c.push(0x6a);
    local_set(&mut c, V);
    i32_const(&mut c, F64_LIMBS_ADDR);
    local_get(&mut c, K);
    i32_const(&mut c, 4);
    c.push(0x6c);
    c.push(0x6a);
    local_get(&mut c, V);
    i32_const(&mut c, 10_000);
    c.push(0x70); // rem_u
    i32_store(&mut c, 0);
    local_get(&mut c, V);
    i32_const(&mut c, 10_000);
    c.push(0x6e); // div_u
    local_set(&mut c, CARRY);
    local_get(&mut c, K);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, K);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);
    // if carry != 0 { limbs[used] = carry; used += 1 }
    local_get(&mut c, CARRY);
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, F64_LIMBS_ADDR);
    local_get(&mut c, USED);
    i32_const(&mut c, 4);
    c.push(0x6c);
    c.push(0x6a);
    local_get(&mut c, CARRY);
    i32_store(&mut c, 0);
    local_get(&mut c, USED);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, USED);
    c.push(0x0b);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);

    // Format top limb unpadded into F64_DIGITS_ADDR..COUNT
    i32_const(&mut c, 0);
    local_set(&mut c, COUNT);
    i32_const(&mut c, F64_LIMBS_ADDR);
    local_get(&mut c, USED);
    i32_const(&mut c, 1);
    c.push(0x6b);
    i32_const(&mut c, 4);
    c.push(0x6c);
    c.push(0x6a);
    i32_load(&mut c, 0);
    local_set(&mut c, LIMB);
    // emit digits of LIMB without leading zeros (limb > 0)
    // thresholds: 1000, 100, 10, 1
    let emit_thresh = |c: &mut Vec<u8>, div: u32, always: bool| {
        if !always {
            local_get(c, LIMB);
            i32_const(c, div);
            c.push(0x4f); // ge_u
            c.push(0x04);
            c.push(VOID);
        }
        i32_const(c, F64_DIGITS_ADDR);
        local_get(c, COUNT);
        c.push(0x6a);
        local_get(c, LIMB);
        i32_const(c, div);
        c.push(0x6e);
        i32_const(c, 10);
        c.push(0x70);
        i32_store8(c, 0);
        local_get(c, COUNT);
        i32_const(c, 1);
        c.push(0x6a);
        local_set(c, COUNT);
        if !always {
            c.push(0x0b);
        }
    };
    emit_thresh(&mut c, 1000, false);
    emit_thresh(&mut c, 100, false);
    emit_thresh(&mut c, 10, false);
    emit_thresh(&mut c, 1, true);

    // Remaining limbs (used-2 down to 0), 4 digits each
    local_get(&mut c, USED);
    i32_const(&mut c, 2);
    c.push(0x6b);
    local_set(&mut c, K);
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, K);
    i32_const(&mut c, 0);
    c.push(0x48); // lt_s
    c.push(0x0d);
    leb_u32(&mut c, 1);
    i32_const(&mut c, F64_LIMBS_ADDR);
    local_get(&mut c, K);
    i32_const(&mut c, 4);
    c.push(0x6c);
    c.push(0x6a);
    i32_load(&mut c, 0);
    local_set(&mut c, LIMB);
    for div in [1000u32, 100, 10, 1] {
        i32_const(&mut c, F64_DIGITS_ADDR);
        local_get(&mut c, COUNT);
        c.push(0x6a);
        local_get(&mut c, LIMB);
        i32_const(&mut c, div);
        c.push(0x6e);
        i32_const(&mut c, 10);
        c.push(0x70);
        i32_store8(&mut c, 0);
        local_get(&mut c, COUNT);
        i32_const(&mut c, 1);
        c.push(0x6a);
        local_set(&mut c, COUNT);
    }
    local_get(&mut c, K);
    i32_const(&mut c, 1);
    c.push(0x6b);
    local_set(&mut c, K);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);

    // Sticky = any digits[18..count] != 0
    i32_const(&mut c, 0);
    local_set(&mut c, STICKY);
    i32_const(&mut c, 18);
    local_set(&mut c, K);
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, K);
    local_get(&mut c, COUNT);
    c.push(0x4f);
    c.push(0x0d);
    leb_u32(&mut c, 1);
    i32_const(&mut c, F64_DIGITS_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    i32_load8_u(&mut c, 0);
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, 1);
    local_set(&mut c, STICKY);
    c.push(0x0b);
    local_get(&mut c, K);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, K);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);

    // Copy 17 digits (0-padded if k >= count) into F64_OUT_ADDR+2..+19 (we write sign/dot later)
    i32_const(&mut c, 0);
    local_set(&mut c, K);
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, K);
    i32_const(&mut c, 17);
    c.push(0x4f);
    c.push(0x0d);
    leb_u32(&mut c, 1);
    i32_const(&mut c, F64_OUT_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    local_get(&mut c, K);
    local_get(&mut c, COUNT);
    c.push(0x49); // lt_u
    c.push(0x04);
    c.push(VAL_I32);
    i32_const(&mut c, F64_DIGITS_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    i32_load8_u(&mut c, 0);
    c.push(0x05);
    i32_const(&mut c, 0);
    c.push(0x0b);
    i32_store8(&mut c, 0);
    local_get(&mut c, K);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, K);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);

    // up = count > 17 && (d17 > 5 || (d17 == 5 && (sticky || (d16 & 1))))
    i32_const(&mut c, 0);
    local_set(&mut c, UP);
    local_get(&mut c, COUNT);
    i32_const(&mut c, 17);
    c.push(0x4b); // gt_u
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, F64_DIGITS_ADDR + 17);
    i32_load8_u(&mut c, 0);
    local_set(&mut c, V); // d17
    i32_const(&mut c, F64_OUT_ADDR + 16);
    i32_load8_u(&mut c, 0);
    local_set(&mut c, D16);
    local_get(&mut c, V);
    i32_const(&mut c, 5);
    c.push(0x4b); // d17 > 5
    local_get(&mut c, V);
    i32_const(&mut c, 5);
    c.push(0x46); // d17 == 5
    local_get(&mut c, STICKY);
    local_get(&mut c, D16);
    i32_const(&mut c, 1);
    c.push(0x71);
    c.push(0x72); // sticky || (d16 & 1)
    c.push(0x71); // &&
    c.push(0x72); // ||
    local_set(&mut c, UP);
    c.push(0x0b);

    // Round up carry propagation
    i32_const(&mut c, 0);
    local_set(&mut c, OVERFLOWED);
    local_get(&mut c, UP);
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, 16);
    local_set(&mut c, K);
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, K);
    i32_const(&mut c, 0);
    c.push(0x48); // k < 0
    c.push(0x0d);
    leb_u32(&mut c, 1);
    i32_const(&mut c, F64_OUT_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    i32_load8_u(&mut c, 0);
    i32_const(&mut c, 9);
    c.push(0x47); // != 9
    c.push(0x0d);
    leb_u32(&mut c, 1);
    i32_const(&mut c, F64_OUT_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    i32_const(&mut c, 0);
    i32_store8(&mut c, 0);
    local_get(&mut c, K);
    i32_const(&mut c, 1);
    c.push(0x6b);
    local_set(&mut c, K);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);
    local_get(&mut c, K);
    i32_const(&mut c, 0);
    c.push(0x48);
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, 1);
    local_set(&mut c, OVERFLOWED);
    i32_const(&mut c, F64_OUT_ADDR);
    i32_const(&mut c, 1);
    i32_store8(&mut c, 0);
    c.push(0x05);
    i32_const(&mut c, F64_OUT_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    i32_const(&mut c, F64_OUT_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    i32_load8_u(&mut c, 0);
    i32_const(&mut c, 1);
    c.push(0x6a);
    i32_store8(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);

    // exponent = count - 1 + (if power < 0 { power } else { 0 }) + overflowed
    local_get(&mut c, COUNT);
    i32_const(&mut c, 1);
    c.push(0x6b);
    local_get(&mut c, POWER);
    i32_const(&mut c, 0);
    c.push(0x48);
    c.push(0x04);
    c.push(VAL_I32);
    local_get(&mut c, POWER);
    c.push(0x05);
    i32_const(&mut c, 0);
    c.push(0x0b);
    c.push(0x6a);
    local_get(&mut c, OVERFLOWED);
    c.push(0x6a);
    local_set(&mut c, EXPONENT);

    // Assemble final string at F64_OUT_ADDR+32..POS
    i32_const(&mut c, F64_OUT_ADDR + 32);
    local_set(&mut c, POS);
    local_get(&mut c, SIGN);
    c.push(0x04);
    c.push(VOID);
    local_get(&mut c, POS);
    i32_const(&mut c, u32::from(b'-'));
    i32_store8(&mut c, 0);
    local_get(&mut c, POS);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, POS);
    c.push(0x0b);
    // first digit + '.'
    local_get(&mut c, POS);
    i32_const(&mut c, F64_OUT_ADDR);
    i32_load8_u(&mut c, 0);
    i32_const(&mut c, u32::from(b'0'));
    c.push(0x6a);
    i32_store8(&mut c, 0);
    local_get(&mut c, POS);
    i32_const(&mut c, u32::from(b'.'));
    i32_store8(&mut c, 1);
    local_get(&mut c, POS);
    i32_const(&mut c, 2);
    c.push(0x6a);
    local_set(&mut c, POS);
    // 16 fractional digits
    i32_const(&mut c, 1);
    local_set(&mut c, K);
    c.push(0x02);
    c.push(VOID);
    c.push(0x03);
    c.push(VOID);
    local_get(&mut c, K);
    i32_const(&mut c, 17);
    c.push(0x4f);
    c.push(0x0d);
    leb_u32(&mut c, 1);
    local_get(&mut c, POS);
    i32_const(&mut c, F64_OUT_ADDR);
    local_get(&mut c, K);
    c.push(0x6a);
    i32_load8_u(&mut c, 0);
    i32_const(&mut c, u32::from(b'0'));
    c.push(0x6a);
    i32_store8(&mut c, 0);
    local_get(&mut c, POS);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, POS);
    local_get(&mut c, K);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, K);
    c.push(0x0c);
    leb_u32(&mut c, 0);
    c.push(0x0b);
    c.push(0x0b);
    // 'e' + sign
    local_get(&mut c, POS);
    i32_const(&mut c, u32::from(b'e'));
    i32_store8(&mut c, 0);
    local_get(&mut c, POS);
    local_get(&mut c, EXPONENT);
    i32_const(&mut c, 0);
    c.push(0x48);
    c.push(0x04);
    c.push(VAL_I32);
    i32_const(&mut c, u32::from(b'-'));
    c.push(0x05);
    i32_const(&mut c, u32::from(b'+'));
    c.push(0x0b);
    i32_store8(&mut c, 1);
    local_get(&mut c, POS);
    i32_const(&mut c, 2);
    c.push(0x6a);
    local_set(&mut c, POS);
    // mag = abs(exponent)
    local_get(&mut c, EXPONENT);
    i32_const(&mut c, 0);
    c.push(0x48);
    c.push(0x04);
    c.push(VAL_I32);
    i32_const(&mut c, 0);
    local_get(&mut c, EXPONENT);
    c.push(0x6b);
    c.push(0x05);
    local_get(&mut c, EXPONENT);
    c.push(0x0b);
    local_set(&mut c, MAG);
    // hundreds digit if >= 100
    local_get(&mut c, MAG);
    i32_const(&mut c, 100);
    c.push(0x4f);
    c.push(0x04);
    c.push(VOID);
    local_get(&mut c, POS);
    local_get(&mut c, MAG);
    i32_const(&mut c, 100);
    c.push(0x6e);
    i32_const(&mut c, u32::from(b'0'));
    c.push(0x6a);
    i32_store8(&mut c, 0);
    local_get(&mut c, POS);
    i32_const(&mut c, 1);
    c.push(0x6a);
    local_set(&mut c, POS);
    c.push(0x0b);
    // tens + ones
    local_get(&mut c, POS);
    local_get(&mut c, MAG);
    i32_const(&mut c, 10);
    c.push(0x6e);
    i32_const(&mut c, 10);
    c.push(0x70);
    i32_const(&mut c, u32::from(b'0'));
    c.push(0x6a);
    i32_store8(&mut c, 0);
    local_get(&mut c, POS);
    local_get(&mut c, MAG);
    i32_const(&mut c, 10);
    c.push(0x70);
    i32_const(&mut c, u32::from(b'0'));
    c.push(0x6a);
    i32_store8(&mut c, 1);
    local_get(&mut c, POS);
    i32_const(&mut c, 2);
    c.push(0x6a);
    local_set(&mut c, POS);

    i32_const(&mut c, IOVEC_ADDR);
    i32_const(&mut c, F64_OUT_ADDR + 32);
    i32_store(&mut c, 0);
    i32_const(&mut c, IOVEC_ADDR);
    local_get(&mut c, POS);
    i32_const(&mut c, F64_OUT_ADDR + 32);
    c.push(0x6b);
    i32_store(&mut c, 4);

    encode_func_body(&[(18, VAL_I32), (2, VAL_I64)], &c)
}

pub(crate) fn build_print_f64() -> Vec<u8> {
    // params: 0 bits (i64), 1 fd (i32), 2 nl (i32)
    let mut c = Vec::new();
    local_get(&mut c, 0);
    call(&mut c, FN_FORMAT_F64);
    i32_const(&mut c, IOVEC_ADDR);
    i32_load(&mut c, 0);
    i32_const(&mut c, IOVEC_ADDR);
    i32_load(&mut c, 4);
    local_get(&mut c, 1);
    call(&mut c, FN_WRITE_BYTES);
    local_get(&mut c, 2);
    c.push(0x04);
    c.push(VOID);
    i32_const(&mut c, LIT_NL);
    i32_const(&mut c, 1);
    local_get(&mut c, 1);
    call(&mut c, FN_WRITE_BYTES);
    c.push(0x0b);
    encode_func_body(&[], &c)
}

pub(crate) fn build_f64_to_str() -> Vec<u8> {
    // param: 0 bits (i64) -> i64 (string ptr)
    let mut c = Vec::new();
    local_get(&mut c, 0);
    call(&mut c, FN_FORMAT_F64);
    i32_const(&mut c, IOVEC_ADDR);
    i32_load(&mut c, 0);
    i32_const(&mut c, IOVEC_ADDR);
    i32_load(&mut c, 4);
    call(&mut c, FN_ALLOC_STRING);
    encode_func_body(&[], &c)
}
