//! Bài 3. Mỗi hàm dưới đây KHÔNG biên dịch được. Sửa cho biên dịch được và test qua.
//!
//! Luật:
//! - Không sửa phần test, không xóa dòng `assert`.
//! - Được sửa thân hàm. Được sửa chữ ký hàm (kiểu tham số, kiểu trả về) nếu cần.
//! - Sửa ít nhất có thể. Không dùng `.clone()` trừ khi không còn cách nào khác.
//! - Sửa từng hàm một, từ trên xuống. Mỗi hàm, ghi vào BAO_CAO.md:
//!   mã lỗi (E....), compiler nói gì (bằng lời của bạn), bạn sửa thế nào.
//!
//! Đọc thông báo lỗi từ đầu tới cuối, kể cả các dòng `help:` và `note:`.
//! Muốn compiler giải thích dài hơn: cargo --explain E0382
//!
//! Chạy riêng bài này: cargo test fix_me

/// Lỗi 1. Chào từng người, rồi in số người đã chào.
pub fn greet_all(names: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for name in names.iter() {
        println!("xin chào {name}");
        out.push(format!("Xin chào {name}"));
    }
    println!("đã chào {} người", names.len());
    out
}

/// Lỗi 2. Thêm vào cuối danh sách gấp đôi điểm cao nhất; trả về điểm cao nhất.
/// Danh sách rỗng thì không làm gì, trả 0.
pub fn push_double_max(scores: &mut Vec<u32>) -> u32 {
    let max = match scores.iter().max() {
        Some(m) => *m,
        None => return 0,
    };
    scores.push(max * 2);
    max
}

/// Lỗi 3. Tiêu đề viết hoa.
// pub fn shout(title: &str) -> &str {
//     // let upper = title.to_uppercase();
//     // &upper
//     title.to_uppercase().leak()
// }

pub fn shout(title: &str) -> String {
    // let upper = title.to_uppercase();
    // &upper
    title.to_uppercase()
}

/// Lỗi 4. Đổi chỗ phần tử đầu và phần tử cuối. Ít hơn 2 phần tử thì không làm gì.
pub fn swap_ends(v: &mut [String]) {
    if v.len() < 2 {
        return;
    }
    // let first = &mut v[0];
    // let last = &mut v[v.len() - 1];
    // std::mem::swap(first, last);
    let last_idx = v.len() - 1;
    v.swap(0, last_idx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_everyone() {
        let out = greet_all(vec!["An".to_string(), "Bình".to_string()]);
        assert_eq!(out, vec!["Xin chào An", "Xin chào Bình"]);
    }

    #[test]
    fn pushes_double_the_max() {
        let mut scores = vec![3, 9, 4];
        assert_eq!(push_double_max(&mut scores), 9);
        assert_eq!(scores, vec![3, 9, 4, 18]);

        let mut empty: Vec<u32> = vec![];
        assert_eq!(push_double_max(&mut empty), 0);
        assert!(empty.is_empty());
    }

    #[test]
    fn shouts() {
        assert_eq!(shout("đi chợ"), "ĐI CHỢ");
    }

    #[test]
    fn swaps_the_ends() {
        let mut v = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        swap_ends(&mut v);
        assert_eq!(v, vec!["c", "b", "a"]);

        let mut one = vec!["a".to_string()];
        swap_ends(&mut one);
        assert_eq!(one, vec!["a"]);
    }
}
