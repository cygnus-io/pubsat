//! Pairwise vs sequential at-most-one encoding cost.
//!
//! The encoder switches from pairwise (O(n²) clauses) to
//! sequential/ladder (O(n) clauses with auxiliary vars) at
//! `n > 4`. This bench measures the end-to-end cost (encode +
//! solve) on `AtMostOne` constraints of varying size against the
//! Varisat backend. Keeps the chosen threshold honest — if a
//! future change tips the trade-off, the numbers here surface it.

use std::sync::Arc;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use pubsat::constraint::Constraint;
use pubsat::encoding::ConstraintEncoder;
use pubsat::registry::MockRegistry;
use pubsat::sat::{SatSolution, SolverBackend, SolverConfig, create_solver_with_backend};
use semver::Version;
use tokio::runtime::Runtime;

async fn encode_and_solve_at_most_one(n: usize) {
    // Build a MockRegistry with one package and `n` versions, then
    // encode `AtMostOne + AtLeastOne` so the solver actually has
    // to pick one. The AtLeastOne keeps the trivial all-false
    // model from satisfying the problem (which would let the
    // solver fast-path past the at-most-one clauses).
    let mut version_strs: Vec<String> = Vec::with_capacity(n);
    let mut versions: Vec<Version> = Vec::with_capacity(n);
    for i in 0..n {
        let v = Version::new(1, 0, i as u64);
        version_strs.push(v.to_string());
        versions.push(v);
    }
    let version_refs: Vec<&str> = version_strs.iter().map(|s| s.as_str()).collect();

    let registry = Arc::new(MockRegistry::new().with_versions("pkg", &version_refs));
    let mut encoder = ConstraintEncoder::new(registry);

    encoder
        .encode_constraint(&Constraint::AtMostOne {
            package: "pkg".into(),
            versions: versions.clone(),
        })
        .await
        .unwrap();
    encoder
        .encode_constraint(&Constraint::AtLeastOne {
            package: "pkg".into(),
            versions,
        })
        .await
        .unwrap();

    let problem = encoder.build_problem();
    let mut solver = create_solver_with_backend(SolverBackend::Varisat, SolverConfig::default())
        .await
        .unwrap();
    let solution = solver.solve(&problem).await.unwrap();
    assert!(matches!(solution, SatSolution::Satisfiable(_)));
}

fn at_most_one_threshold(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("encoding/at_most_one");

    // 3 stays in the pairwise regime; 5 / 10 / 20 / 50 are
    // sequential. Spans the threshold and well past it.
    for &n in &[3usize, 5, 10, 20, 50] {
        group.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, &n| {
            b.to_async(&rt).iter(|| encode_and_solve_at_most_one(n));
        });
    }
    group.finish();
}

criterion_group!(benches, at_most_one_threshold);
criterion_main!(benches);
