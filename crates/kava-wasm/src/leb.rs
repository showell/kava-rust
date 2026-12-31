pub(crate) const WASM_MAGIC: [u8; 8] = [0x00, b'a', b's', b'm', 0x01, 0x00, 0x00, 0x00];

pub(crate) const SEC_TYPE: u8 = 1;
pub(crate) const SEC_IMPORT: u8 = 2;
pub(crate) const SEC_FUNCTION: u8 = 3;
pub(crate) const SEC_MEMORY: u8 = 5;
pub(crate) const SEC_GLOBAL: u8 = 6;
pub(crate) const SEC_EXPORT: u8 = 7;
pub(crate) const SEC_CODE: u8 = 10;
pub(crate) const SEC_DATA: u8 = 11;

pub(crate) const VAL_I32: u8 = 0x7f;
pub(crate) const VAL_I64: u8 = 0x7e;
pub(crate) const VAL_F64: u8 = 0x7c;
pub(crate) const VOID: u8 = 0x40;

pub(crate) fn leb_u32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

pub(crate) fn leb_i64(out: &mut Vec<u8>, mut value: i64) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if !done {
            byte |= 0x80;
        }
        out.push(byte);
        if done {
            break;
        }
    }
}

pub(crate) fn write_name(out: &mut Vec<u8>, name: &str) {
    leb_u32(out, u32::try_from(name.len()).expect("name fits in u32"));
    out.extend_from_slice(name.as_bytes());
}

pub(crate) fn write_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    leb_u32(
        out,
        u32::try_from(payload.len()).expect("section fits in u32"),
    );
    out.extend_from_slice(payload);
}

pub(crate) fn i32_const(out: &mut Vec<u8>, value: u32) {
    out.push(0x41);
    leb_i64(out, i64::from(value as i32));
}

pub(crate) fn i64_const(out: &mut Vec<u8>, value: i64) {
    out.push(0x42);
    leb_i64(out, value);
}

pub(crate) fn f64_const(out: &mut Vec<u8>, bits: u64) {
    out.push(0x44);
    out.extend_from_slice(&bits.to_le_bytes());
}

pub(crate) fn local_get(out: &mut Vec<u8>, idx: u32) {
    out.push(0x20);
    leb_u32(out, idx);
}

pub(crate) fn local_set(out: &mut Vec<u8>, idx: u32) {
    out.push(0x21);
    leb_u32(out, idx);
}

pub(crate) fn global_get(out: &mut Vec<u8>, idx: u32) {
    out.push(0x23);
    leb_u32(out, idx);
}

pub(crate) fn global_set(out: &mut Vec<u8>, idx: u32) {
    out.push(0x24);
    leb_u32(out, idx);
}

pub(crate) fn i32_store(out: &mut Vec<u8>, offset: u32) {
    out.push(0x36);
    leb_u32(out, 2);
    leb_u32(out, offset);
}

pub(crate) fn i32_store8(out: &mut Vec<u8>, offset: u32) {
    out.push(0x3a);
    leb_u32(out, 0);
    leb_u32(out, offset);
}

pub(crate) fn call(out: &mut Vec<u8>, func_idx: u32) {
    out.push(0x10);
    leb_u32(out, func_idx);
}

pub(crate) fn encode_func_body(locals: &[(u32, u8)], code: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    leb_u32(
        &mut body,
        u32::try_from(locals.len()).expect("local groups fit in u32"),
    );
    for &(count, ty) in locals {
        leb_u32(&mut body, count);
        body.push(ty);
    }
    body.extend_from_slice(code);
    body.push(0x0b); // end
    let mut wrapped = Vec::new();
    leb_u32(
        &mut wrapped,
        u32::try_from(body.len()).expect("body fits in u32"),
    );
    wrapped.extend_from_slice(&body);
    wrapped
}
