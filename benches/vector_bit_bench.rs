use bitvec::prelude::*;
use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
use vector_bit::VectorBit;

// ============================================================================
// HELPERS DI SETUP
// ============================================================================

fn create_bitvec(size: usize) -> BitVec<u8, Msb0> {
    let mut bv = BitVec::<u8, Msb0>::with_capacity(size);
    for i in 0..size {
        bv.push(i % 2 == 0);
    }
    bv
}

fn create_vector_bit(size: usize) -> VectorBit {
    let mut vb = VectorBit::with_capacity(size);
    for i in 0..size {
        vb.push((i % 2 == 0) as u8);
    }
    vb
}

// ============================================================================
// BENCHMARK: SINGOLE OPERAZIONI (Tempi in ns o µs)
// ============================================================================

fn bench_push(c: &mut Criterion) {
    let mut group = c.benchmark_group("push (singola operazione)");
    // Capacità grande per misurare il costo ammortizzato senza riallocazioni frequenti
    group.bench_function("bitvec", |b| {
        let mut bv: BitVec<u8, Msb0> = BitVec::with_capacity(10_000);
        b.iter(|| bv.push(black_box(true)))
    });
    group.bench_function("vector_bit", |b| {
        let mut vb = VectorBit::with_capacity(10_000);
        b.iter(|| vb.push(black_box(1)))
    });
    group.finish();
}

fn bench_pop(c: &mut Criterion) {
    let mut group = c.benchmark_group("pop (singola operazione)");
    // iter_batched crea un nuovo vettore pieno per ogni misurazione,
    // così misuriamo SOLO il costo della pop, senza panico da vettore vuoto.
    group.bench_function("bitvec", |b| {
        b.iter_batched(
            || create_bitvec(1000),
            |mut bv| black_box(bv.pop()),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("vector_bit", |b| {
        b.iter_batched(
            || create_vector_bit(1000),
            |mut vb| black_box(vb.pop()),
            BatchSize::SmallInput,
        )
    });
    group.finish();
}

fn bench_len(c: &mut Criterion) {
    let mut group = c.benchmark_group("len (singola operazione)");
    let bv = create_bitvec(1000);
    let vb = create_vector_bit(1000);
    group.bench_function("bitvec", |b| b.iter(|| black_box(bv.len())));
    group.bench_function("vector_bit", |b| b.iter(|| black_box(vb.len())));
    group.finish();
}

fn bench_empty(c: &mut Criterion) {
    let mut group = c.benchmark_group("is_empty (singola operazione)");
    let bv = create_bitvec(1000);
    let vb = create_vector_bit(1000);
    group.bench_function("bitvec", |b| b.iter(|| black_box(bv.is_empty())));
    group.bench_function("vector_bit", |b| b.iter(|| black_box(vb.empty())));
    group.finish();
}

fn bench_access_bit(c: &mut Criterion) {
    let mut group = c.benchmark_group("access_bit (singola lettura)");
    let bv = create_bitvec(1000);
    let vb = create_vector_bit(1000);
    group.bench_function("bitvec", |b| {
        b.iter(|| black_box(bv.get(black_box(500)).map_or(false, |x| *x)))
    });
    group.bench_function("vector_bit", |b| {
        b.iter(|| black_box(vb.access(black_box(500))))
    });
    group.finish();
}

fn bench_set_bit(c: &mut Criterion) {
    let mut group = c.benchmark_group("set_bit (singola scrittura)");
    group.bench_function("bitvec", |b| {
        b.iter_batched(
            || create_bitvec(1000),
            |mut bv| {
                bv.set(black_box(500), black_box(true));
                bv
            },
            BatchSize::SmallInput,
        )
    });
    group.bench_function("vector_bit", |b| {
        b.iter_batched(
            || create_vector_bit(1000),
            |mut vb| {
                vb.assign(black_box(500), black_box(1));
                vb
            },
            BatchSize::SmallInput,
        )
    });
    group.finish();
}

// ============================================================================
// BENCHMARK: OPERAZIONI BULK (Tempi in µs)
// ============================================================================

fn bench_clone(c: &mut Criterion) {
    let mut group = c.benchmark_group("clone (copia profonda di 1000 elementi)");
    let bv = create_bitvec(1000);
    let vb = create_vector_bit(1000);
    group.bench_function("bitvec", |b| b.iter(|| black_box(bv.clone())));
    group.bench_function("vector_bit", |b| b.iter(|| black_box(vb.dup())));
    group.finish();
}

fn bench_to_string(c: &mut Criterion) {
    let mut group = c.benchmark_group("to_string (conversione di 1000 elementi)");
    let bv = create_bitvec(1000);
    let vb = create_vector_bit(1000);

    group.bench_function("bitvec", |b| {
        b.iter(|| {
            let s: String = bv.iter().map(|b| if *b { '1' } else { '0' }).collect();
            black_box(s);
        })
    });
    group.bench_function("vector_bit", |b| {
        b.iter(|| {
            let len = vb.len();
            let mut s = String::with_capacity(len);
            for i in 0..len {
                s.push(if vb.access(i) == 1 { '1' } else { '0' });
            }
            black_box(s);
        })
    });
    group.finish();
}

fn bench_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("confronto (1000 elementi)");
    let bv1 = create_bitvec(1000);
    let bv2 = create_bitvec(1000);
    let vb1 = create_vector_bit(1000);
    let vb2 = create_vector_bit(1000);

    group.bench_function("bitvec", |b| b.iter(|| black_box(bv1 == bv2)));
    group.bench_function("vector_bit", |b| b.iter(|| black_box(vb1.equal(&vb2))));
    group.finish();
}

fn bench_concatenazione(c: &mut Criterion) {
    let mut group = c.benchmark_group("concatenazione (500 + 500 elementi)");
    let bv1 = create_bitvec(500);
    let bv2 = create_bitvec(500);
    let vb1 = create_vector_bit(500);
    let vb2 = create_vector_bit(500);

    group.bench_function("bitvec", |b| {
        b.iter(|| {
            let mut target = bv1.clone();
            target.extend(bv2.iter());
            black_box(target);
        })
    });
    group.bench_function("vector_bit", |b| {
        b.iter(|| {
            let mut target = vb1.dup();
            let len = vb2.len();
            for i in 0..len {
                target.push(vb2.access(i));
            }
            black_box(target);
        })
    });
    group.finish();
}

fn bench_iterazione(c: &mut Criterion) {
    let mut group = c.benchmark_group("iterazione (scansione di 1000 elementi)");
    let bv = create_bitvec(1000);
    let vb = create_vector_bit(1000);

    group.bench_function("bitvec", |b| {
        b.iter(|| {
            let mut sum = 0;
            for bit in bv.iter() {
                if *bit { sum += 1; }
            }
            black_box(sum);
        })
    });
    group.bench_function("vector_bit", |b| {
        b.iter(|| {
            let mut sum = 0;
            let len = vb.len();
            for i in 0..len {
                if vb.access(i) == 1 { sum += 1; }
            }
            black_box(sum);
        })
    });
    group.finish();
}

fn bench_from_str(c: &mut Criterion) {
    let mut group = c.benchmark_group("parsing_da_str (1000 caratteri)");
    let s: String = (0..1000).map(|i| if i % 2 == 0 { '1' } else { '0' }).collect();

    group.bench_function("bitvec", |b| {
        b.iter(|| {
            let bv: BitVec<u8, Msb0> = s.chars()
                .filter_map(|c| match c { '1' => Some(true), '0' => Some(false), _ => None })
                .collect();
            black_box(bv);
        })
    });
    group.bench_function("vector_bit", |b| {
        b.iter(|| {
            let mut vb = VectorBit::with_capacity(s.len());
            for c in s.chars() {
                if c == '1' { vb.push(1); } else if c == '0' { vb.push(0); }
            }
            black_box(vb);
        })
    });
    group.finish();
}

// ============================================================================
// REGISTRAZIONE
// ============================================================================

criterion_group!(
    benches,
    bench_push,
    bench_pop,
    bench_len,
    bench_empty,
    bench_access_bit,
    bench_set_bit,
    bench_clone,
    bench_to_string,
    bench_comparison,
    bench_concatenazione,
    bench_iterazione,
    bench_from_str
);

criterion_main!(benches);
