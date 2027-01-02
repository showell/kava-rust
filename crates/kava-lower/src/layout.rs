use kava_check::{EnumDef, EnumId, RecordDef, RecordId, ValueType};
use kava_vocab::{Id, IntegerType, ScalarType};

use crate::SlotArrayLayout;

/// Aggregates with `<= SLOT_LEAF_THRESHOLD` scalar leaves (and no slot-typed fields)
/// stay flat scalarized in registers/locals and SoA arrays; larger aggregates use
/// abstract word-indexed `Slot(N)` stack frames and packed AoS `SlotArray(N)`.
pub const SLOT_LEAF_THRESHOLD: usize = 16;

pub(crate) struct RecordLayout {
    /// Non-empty for flat (`!is_slot`) records; empty for slot records.
    pub(crate) leaves: Vec<ScalarType>,
    pub(crate) word_count: u32,
    pub(crate) byte_size: u32,
    pub(crate) is_slot: bool,
    /// Contiguous `[start..end)` word/leaf range per field.
    pub(crate) field_ranges: Vec<(u32, u32)>,
}

#[derive(Clone)]
pub(crate) enum EnumLayout {
    Flat {
        leaves: Vec<ScalarType>,
        /// For each variant tag `v`, for each payload field `f`, the leaf slot indices (`>= 1`).
        variant_field_slots: Vec<Vec<Vec<usize>>>,
        byte_size: u32,
    },
    Slot {
        word_count: u32,
        byte_size: u32,
        /// For each variant tag `v`, for each payload field `f`, contiguous `[start..end)` words (`>= 1`).
        variant_field_ranges: Vec<Vec<(u32, u32)>>,
    },
}

impl EnumLayout {
    pub(crate) fn is_slot(&self) -> bool {
        matches!(self, EnumLayout::Slot { .. })
    }

    pub(crate) fn word_count(&self) -> u32 {
        match self {
            EnumLayout::Flat { leaves, .. } => {
                u32::try_from(leaves.len()).expect("enum leaves fit u32")
            }
            EnumLayout::Slot { word_count, .. } => *word_count,
        }
    }

    pub(crate) fn byte_size(&self) -> u32 {
        match self {
            EnumLayout::Flat { byte_size, .. } | EnumLayout::Slot { byte_size, .. } => *byte_size,
        }
    }

    pub(crate) fn flat_leaves(&self) -> &[ScalarType] {
        let EnumLayout::Flat { leaves, .. } = self else {
            unreachable!("flat_leaves called on slot enum");
        };
        leaves
    }
}

fn ensure_record_layout(
    id: RecordId,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
) -> (bool, u32, u32) {
    if let Some(l) = &rec_layouts[id.index()] {
        return (l.is_slot, l.word_count, l.byte_size);
    }
    let fields = &records[id.index()].fields;
    let mut any_slot = false;
    let mut total_words: u32 = 0;
    let mut total_bytes: u32 = 0;
    let mut field_ranges = Vec::with_capacity(fields.len());

    for field in fields {
        let (is_slot, words, bytes) =
            resolve_ty_metrics(field.ty, records, enums, rec_layouts, enum_layouts);
        if is_slot {
            any_slot = true;
        }
        let start = total_words;
        total_words += words;
        total_bytes += bytes;
        field_ranges.push((start, total_words));
    }

    let is_slot = any_slot || (total_words as usize) > SLOT_LEAF_THRESHOLD;
    let leaves = if is_slot {
        Vec::new()
    } else {
        let mut out = Vec::with_capacity(total_words as usize);
        for field in fields {
            push_flat_scalar_types(field.ty, rec_layouts, enum_layouts, &mut out);
        }
        debug_assert_eq!(out.len(), total_words as usize);
        out
    };

    rec_layouts[id.index()] = Some(RecordLayout {
        leaves,
        word_count: total_words,
        byte_size: total_bytes,
        is_slot,
        field_ranges,
    });
    (is_slot, total_words, total_bytes)
}

fn ensure_enum_layout(
    id: EnumId,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
) -> (bool, u32, u32) {
    if let Some(l) = &enum_layouts[id.index()] {
        return (l.is_slot(), l.word_count(), l.byte_size());
    }
    let def = &enums[id.index()];
    let mut any_slot = false;
    let mut max_variant_words: u32 = 0;
    let mut max_variant_bytes: u32 = 0;
    let mut variant_field_ranges: Vec<Vec<(u32, u32)>> = Vec::with_capacity(def.variants.len());

    for v in &def.variants {
        let mut cursor: u32 = 1; // word 0 is the u8 discriminant tag
        let mut v_bytes: u32 = 0;
        let mut ranges = Vec::with_capacity(v.fields.len());
        for &fty in &v.fields {
            let (is_slot, words, bytes) =
                resolve_ty_metrics(fty, records, enums, rec_layouts, enum_layouts);
            if is_slot {
                any_slot = true;
            }
            let start = cursor;
            cursor += words;
            v_bytes += bytes;
            ranges.push((start, cursor));
        }
        max_variant_words = max_variant_words.max(cursor - 1);
        max_variant_bytes = max_variant_bytes.max(v_bytes);
        variant_field_ranges.push(ranges);
    }

    if any_slot {
        let word_count = 1 + max_variant_words;
        let byte_size = 1 + max_variant_bytes;
        enum_layouts[id.index()] = Some(EnumLayout::Slot {
            word_count,
            byte_size,
            variant_field_ranges,
        });
        return (true, word_count, byte_size);
    }

    // All variant fields are flat: compute flat per-ScalarType union buckets and check threshold.
    let mut variant_field_leaves: Vec<Vec<Vec<ScalarType>>> =
        Vec::with_capacity(def.variants.len());
    let mut max_counts = [0usize; 6];
    for v in &def.variants {
        let mut counts = [0usize; 6];
        let mut f_leaves = Vec::with_capacity(v.fields.len());
        for &fty in &v.fields {
            let mut fl = Vec::new();
            push_flat_scalar_types(fty, rec_layouts, enum_layouts, &mut fl);
            for &sty in &fl {
                counts[sty.bucket_index()] += 1;
            }
            f_leaves.push(fl);
        }
        for (dst, src) in max_counts.iter_mut().zip(counts) {
            *dst = (*dst).max(src);
        }
        variant_field_leaves.push(f_leaves);
    }

    let flat_total_leaves = 1 + max_counts.iter().sum::<usize>();
    if flat_total_leaves > SLOT_LEAF_THRESHOLD {
        let word_count = 1 + max_variant_words;
        let byte_size = 1 + max_variant_bytes;
        enum_layouts[id.index()] = Some(EnumLayout::Slot {
            word_count,
            byte_size,
            variant_field_ranges,
        });
        return (true, word_count, byte_size);
    }

    let mut leaves = vec![ScalarType::Int(IntegerType::U8)];
    let mut bucket_base = [0usize; 6];
    for b in 0..ScalarType::ALL.len() {
        bucket_base[b] = leaves.len();
        for _ in 0..max_counts[b] {
            leaves.push(ScalarType::ALL[b]);
        }
    }
    let flat_byte_size: u32 = leaves.iter().map(|s| s.byte_size()).sum();

    let mut variant_field_slots = Vec::with_capacity(def.variants.len());
    for f_leaves in variant_field_leaves {
        let mut cursor = bucket_base;
        let mut v_slots = Vec::with_capacity(f_leaves.len());
        for fl in f_leaves {
            let mut slots = Vec::with_capacity(fl.len());
            for sty in fl {
                let b = sty.bucket_index();
                let slot = cursor[b];
                cursor[b] += 1;
                debug_assert_eq!(leaves[slot], sty);
                slots.push(slot);
            }
            v_slots.push(slots);
        }
        variant_field_slots.push(v_slots);
    }

    let word_count = u32::try_from(leaves.len()).expect("flat enum words fit u32");
    enum_layouts[id.index()] = Some(EnumLayout::Flat {
        leaves,
        variant_field_slots,
        byte_size: flat_byte_size,
    });
    (false, word_count, flat_byte_size)
}

fn resolve_ty_metrics(
    ty: ValueType,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
) -> (bool, u32, u32) {
    match ty {
        ValueType::Scalar(s) => (false, 1, s.byte_size()),
        ValueType::Bool => (false, 1, IntegerType::U8.byte_size()),
        ValueType::String => (false, 1, IntegerType::U64.byte_size()),
        ValueType::Record(id) => {
            ensure_record_layout(id, records, enums, rec_layouts, enum_layouts)
        }
        ValueType::Enum(id) => ensure_enum_layout(id, records, enums, rec_layouts, enum_layouts),
    }
}

fn push_flat_scalar_types(
    ty: ValueType,
    rec_layouts: &[Option<RecordLayout>],
    enum_layouts: &[Option<EnumLayout>],
    out: &mut Vec<ScalarType>,
) {
    match ty {
        ValueType::Scalar(s) => out.push(s),
        ValueType::Bool => out.push(ScalarType::Int(IntegerType::U8)),
        ValueType::String => out.push(ScalarType::Int(IntegerType::U64)),
        ValueType::Record(id) => {
            if let Some(layout) = &rec_layouts[id.index()] {
                debug_assert!(!layout.is_slot);
                out.extend_from_slice(&layout.leaves);
            }
        }
        ValueType::Enum(id) => {
            if let Some(layout) = &enum_layouts[id.index()] {
                out.extend_from_slice(layout.flat_leaves());
            }
        }
    }
}

pub(crate) fn build_layouts(
    records: &[RecordDef],
    enums: &[EnumDef],
) -> (Vec<RecordLayout>, Vec<EnumLayout>) {
    let mut rec_layouts: Vec<Option<RecordLayout>> = (0..records.len()).map(|_| None).collect();
    let mut enum_layouts: Vec<Option<EnumLayout>> = (0..enums.len()).map(|_| None).collect();
    for i in 0..records.len() {
        ensure_record_layout(
            RecordId::from_index(i),
            records,
            enums,
            &mut rec_layouts,
            &mut enum_layouts,
        );
    }
    for i in 0..enums.len() {
        ensure_enum_layout(
            EnumId::from_index(i),
            records,
            enums,
            &mut rec_layouts,
            &mut enum_layouts,
        );
    }
    let resolved_records: Vec<RecordLayout> = rec_layouts.into_iter().flatten().collect();
    let resolved_enums: Vec<EnumLayout> = enum_layouts.into_iter().flatten().collect();
    assert_eq!(resolved_records.len(), records.len());
    assert_eq!(resolved_enums.len(), enums.len());
    (resolved_records, resolved_enums)
}

pub(crate) fn is_slot_type(
    ty: ValueType,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> bool {
    match ty {
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => false,
        ValueType::Record(id) => layouts[id.index()].is_slot,
        ValueType::Enum(id) => enum_layouts[id.index()].is_slot(),
    }
}

pub(crate) fn type_word_count(
    ty: ValueType,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> u32 {
    match ty {
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => 1,
        ValueType::Record(id) => layouts[id.index()].word_count,
        ValueType::Enum(id) => enum_layouts[id.index()].word_count(),
    }
}

pub(crate) fn type_byte_size(
    ty: ValueType,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> u32 {
    match ty {
        ValueType::Scalar(s) => s.byte_size(),
        ValueType::Bool => IntegerType::U8.byte_size(),
        ValueType::String => IntegerType::U64.byte_size(),
        ValueType::Record(id) => layouts[id.index()].byte_size,
        ValueType::Enum(id) => enum_layouts[id.index()].byte_size(),
    }
}

pub(crate) fn slot_array_layout(
    ty: ValueType,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> SlotArrayLayout {
    SlotArrayLayout {
        elem_words: type_word_count(ty, layouts, enum_layouts),
        elem_byte_size: type_byte_size(ty, layouts, enum_layouts),
    }
}

pub(crate) fn leaf_scalar_types(
    ty: ValueType,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> Vec<ScalarType> {
    match ty {
        ValueType::Scalar(s) => vec![s],
        ValueType::Bool => vec![ScalarType::Int(IntegerType::U8)],
        ValueType::String => vec![ScalarType::Int(IntegerType::U64)],
        ValueType::Record(id) => {
            debug_assert!(!layouts[id.index()].is_slot);
            layouts[id.index()].leaves.clone()
        }
        ValueType::Enum(id) => enum_layouts[id.index()].flat_leaves().to_vec(),
    }
}
