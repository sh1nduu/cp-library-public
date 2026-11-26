/// Returns (value, count) for each consecutive run in input order.
/// An empty slice returns an empty vector.
fn rle<T: Copy + Eq>(values: &[T]) -> Vec<(T, usize)> {
    values
        .chunk_by(|a, b| a == b)
        .map(|run| (run[0], run.len()))
        .collect()
}
