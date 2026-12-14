use std::collections::HashMap;

// pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
//     if n == 0 || text.is_empty() {
//         return Vec::new();
//     }
//     text.split(" ").fold(Vec::new(), |mut acc, s| {
//         if s.is_empty() {
//             return acc;
//         }
//         let lower = s.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
//         match acc.iter_mut().find(|(word, _)| word.contains(&lower)) {
//             Some((_, count)) => *count += 1,
//             None => acc.push((lower.to_string(), 1)),
//         }
//         acc
//     })
// }
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    if n == 0 || text.is_empty() {
        return Vec::new();
    }
    let mut result: Vec<(String, usize)> = text
        .split(|c: char| !c.is_alphanumeric())
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
        .fold(HashMap::new(), |mut acc, word| {
            *acc.entry(word).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect();
    result.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    result.into_iter().take(n).collect()
}
