//! Bài 1. Đề: `DE_BAI.md`, Bài 1. Không sửa chữ ký hàm.
//! `top_words(text, n)`: `n` từ xuất hiện nhiều nhất, kèm số lần.

use std::collections::HashMap;

pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    if n == 0 || text.is_empty() {
        return Vec::new();
    }
    let mut words: HashMap<String, u32> = HashMap::new();
    for i in text.split(|c: char| !c.is_alphanumeric()) {
        if i.is_empty() {
            continue;
        }
        *words.entry(i.to_lowercase()).or_insert(0) += 1;
    }
    let mut result = words
        .into_iter()
        .map(|(k, v)| (k, v as usize))
        .collect::<Vec<_>>();

    result.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    result.into_iter().take(n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mixed_case_and_punctuation() {
        let input = "Đi chợ, đi CHỢ! đi";
        let n = 5;
        let expected = vec![("đi".to_string(), 3), ("chợ".to_string(), 2)];
        assert_eq!(top_words(input, n), expected);
    }

    #[test]
    fn test_tie_breaking_and_limit() {
        let input = "b a b a c";
        let n = 2;
        let expected = vec![("a".to_string(), 2), ("b".to_string(), 2)];
        assert_eq!(top_words(input, n), expected);
    }

    #[test]
    fn test_edge_cases() {
        let expected_empty: Vec<(String, usize)> = Vec::new();

        assert_eq!(top_words("", 3), expected_empty);
        assert_eq!(top_words("xin chào", 0), expected_empty);
        assert_eq!(top_words("!!! ...", 3), expected_empty);
    }

    #[test]
    fn test_alphanumeric_and_complex_separators() {
        let input1 = "rust2024 rust 2024";
        let expected1 = vec![
            ("2024".to_string(), 1),
            ("rust".to_string(), 1),
            ("rust2024".to_string(), 1),
        ];
        assert_eq!(top_words(input1, 10), expected1);

        let input2 = "a\tb\nb,,a;;a";
        let expected2 = vec![("a".to_string(), 3)];
        assert_eq!(top_words(input2, 1), expected2);
    }
}
