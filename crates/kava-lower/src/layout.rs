use kava_check::{EnumDef, EnumId, RecordDef, RecordId, ValueType};
use kava_vocab::{Id, IntegerType, ScalarType};

pub(crate) struct RecordLayout {
    pub(crate) leaves: Vec<ScalarType>,
    pub(crate) field_ranges: Vec<(usize, usize)>,
}

pub(crate) struct EnumLayout {
    pub(crate) leaves: Vec<ScalarType>,
    /// For each variant tag `v`, for each payload field `f`, the leaf slot indices (`>= 1`) in `leaves`.
    pub(crate) variant_field_slots: Vec<Vec<Vec<usize>>>,
}

fn ensure_record_layout(
    id: RecordId,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
) {
    if rec_layouts[id.index()].is_some() {
        return;
    }
    let mut leaves = Vec::new();
    let mut field_ranges = Vec::with_capacity(records[id.index()].fields.len());
    for field in &records[id.index()].fields {
        let start = leaves.len();
        push_scalar_types(field.ty, records, enums, rec_layouts, enum_layouts, &mut leaves);
        field_ranges.push((start, leaves.len()));
    }
    rec_layouts[id.index()] = Some(RecordLayout {
        leaves,
        field_ranges,
    });
}

fn ensure_enum_layout(
    id: EnumId,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
) {
    if enum_layouts[id.index()].is_some() {
        return;
    }
    let def = &enums[id.index()];
    let mut variant_field_leaves: Vec<Vec<Vec<ScalarType>>> = Vec::with_capacity(def.variants.len());
    let mut max_counts = [0usize; 6];
    for v in &def.variants {
        let mut counts = [0usize; 6];
        let mut f_leaves = Vec::with_capacity(v.fields.len());
        for &fty in &v.fields {
            let mut fl = Vec::new();
            push_scalar_types(fty, records, enums, rec_layouts, enum_layouts, &mut fl);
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

    let mut leaves = vec![ScalarType::Int(IntegerType::U8)];
    let mut bucket_base = [0usize; 6];
    for b in 0..ScalarType::ALL.len() {
        bucket_base[b] = leaves.len();
        for _ in 0..max_counts[b] {
            leaves.push(ScalarType::ALL[b]);
        }
    }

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

    enum_layouts[id.index()] = Some(EnumLayout {
        leaves,
        variant_field_slots,
    });
}

fn push_scalar_types(
    ty: ValueType,
    records: &[RecordDef],
    enums: &[EnumDef],
    rec_layouts: &mut [Option<RecordLayout>],
    enum_layouts: &mut [Option<EnumLayout>],
    out: &mut Vec<ScalarType>,
) {
    match ty {
        ValueType::Scalar(s) => out.push(s),
        ValueType::Bool => out.push(ScalarType::Int(IntegerType::U8)),
        ValueType::String => out.push(ScalarType::Int(IntegerType::U64)),
        ValueType::Record(id) => {
            ensure_record_layout(id, records, enums, rec_layouts, enum_layouts);
            if let Some(layout) = &rec_layouts[id.index()] {
                out.extend_from_slice(&layout.leaves);
            }
        }
        ValueType::Enum(id) => {
            ensure_enum_layout(id, records, enums, rec_layouts, enum_layouts);
            if let Some(layout) = &enum_layouts[id.index()] {
                out.extend_from_slice(&layout.leaves);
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

pub(crate) fn leaf_scalar_types(
    ty: ValueType,
    layouts: &[RecordLayout],
    enum_layouts: &[EnumLayout],
) -> Vec<ScalarType> {
    match ty {
        ValueType::Scalar(s) => vec![s],
        ValueType::Bool => vec![ScalarType::Int(IntegerType::U8)],
        ValueType::String => vec![ScalarType::Int(IntegerType::U64)],
        ValueType::Record(id) => layouts[id.index()].leaves.clone(),
        ValueType::Enum(id) => enum_layouts[id.index()].leaves.clone(),
    }
}
