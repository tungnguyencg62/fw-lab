//! Bài 1. Ba cách một hàm nhận dữ liệu:
//!
//! - `&T`     mượn để đọc. Người gọi vẫn giữ dữ liệu, dùng tiếp được.
//! - `&mut T` mượn để sửa. Người gọi vẫn giữ dữ liệu, thấy được thay đổi.
//! - `T`      lấy luôn (move). Người gọi không dùng được dữ liệu đó nữa.
//!
//! Thay mỗi `todo!()` bằng code. Không sửa phần test.
//! Chạy riêng bài này: cargo test basics

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: u64,
    pub title: String,
}

/// Tiêu đề dài nhất, đếm theo **ký tự**, không theo byte.
/// Nhiều tiêu đề cùng dài nhất thì lấy cái **xuất hiện trước**.
/// Danh sách rỗng thì trả `None`.
///
/// Vì sao quan trọng: `"Đi chợ".len()` là 9 (byte), không phải 6 (ký tự).
/// Kiểm tra độ dài tiếng Việt bằng `.len()` là lỗi rất hay gặp khi validate input.
pub fn longest_title(notes: &[Note]) -> Option<&str> {
    notes
        .iter()
        .rev()
        .max_by_key(|note| note.title.chars().count())
        .map(|note| note.title.as_str())
}

/// Số note có tiêu đề từ `min_chars` ký tự trở lên (đếm theo ký tự).
pub fn count_long(notes: &[Note], min_chars: usize) -> usize {
    notes
        .iter()
        .filter(|note| note.title.chars().count() >= min_chars)
        .count()
}

/// Đổi tiêu đề của note. Bỏ khoảng trắng ở hai đầu `new_title`.
/// Sau khi bỏ mà rỗng thì **không đổi gì** và trả `false`; đổi được thì trả `true`.
///
/// Vì sao quan trọng: đây là luật nghiệp vụ "tiêu đề không được trống" mà
/// module notes của framework cũng có (trả lỗi 422).
pub fn rename(note: &mut Note, new_title: &str) -> bool {
    if new_title.trim().is_empty() {
        false
    } else {
        note.title = new_title.trim().to_string();
        true
    }
}

/// Tiêu đề của mọi note, giữ nguyên thứ tự.
/// Hàm **lấy luôn** `notes`, nên lấy được `title` ra mà không phải sao chép.
/// **Không được dùng `.clone()`** trong hàm này.
///
/// Vì sao quan trọng: `clone()` một `String` là cấp phát bộ nhớ mới và chép dữ liệu.
/// Trong API nhận hàng nghìn request mỗi giây, clone thừa làm chậm và tốn RAM.
pub fn into_titles(notes: Vec<Note>) -> Vec<String> {
    notes.into_iter().map(|note| note.title).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u64, title: &str) -> Note {
        Note {
            id,
            title: title.to_string(),
        }
    }

    #[test]
    fn longest_title_counts_characters_not_bytes() {
        // "Đi chợ" có 6 ký tự nhưng 9 byte; "abcdefg" có 7 ký tự, 7 byte.
        let notes = vec![note(1, "Đi chợ"), note(2, "abcdefg")];
        assert_eq!(longest_title(&notes), Some("abcdefg"));
    }

    #[test]
    fn longest_title_keeps_the_first_on_a_tie() {
        let notes = vec![note(1, "abc"), note(2, "xyz"), note(3, "a")];
        assert_eq!(longest_title(&notes), Some("abc"));
    }

    #[test]
    fn longest_title_of_nothing_is_none() {
        assert_eq!(longest_title(&[]), None);
    }

    #[test]
    fn longest_title_only_borrows() {
        let notes = vec![note(1, "một"), note(2, "hai")];
        let _ = longest_title(&notes);
        // `notes` vẫn dùng được: hàm chỉ mượn.
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn count_long_counts_characters() {
        let notes = vec![note(1, "Đi chợ"), note(2, "abcdefg"), note(3, "")];
        assert_eq!(count_long(&notes, 7), 1); // đếm theo byte sẽ ra 2
        assert_eq!(count_long(&notes, 6), 2);
        assert_eq!(count_long(&notes, 0), 3);
    }

    #[test]
    fn rename_trims_the_new_title() {
        let mut n = note(1, "cũ");
        assert!(rename(&mut n, "  mới  "));
        assert_eq!(n.title, "mới");
    }

    #[test]
    fn rename_refuses_an_empty_title() {
        let mut n = note(1, "cũ");
        assert!(!rename(&mut n, "   "));
        assert!(!rename(&mut n, ""));
        assert_eq!(n.title, "cũ");
    }

    #[test]
    fn into_titles_keeps_the_order() {
        let notes = vec![note(1, "a"), note(2, "b"), note(3, "c")];
        assert_eq!(into_titles(notes), vec!["a", "b", "c"]);
        // Thử bỏ `//` ở dòng dưới: compiler báo lỗi gì? Vì sao? Ghi vào BAO_CAO.md rồi để lại `//`.
        // println!("{}", notes.len());
    }
}
