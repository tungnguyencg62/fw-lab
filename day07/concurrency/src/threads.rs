//! Bài 1. Thread và dữ liệu dùng chung.
//!
//! Ngày 6 dùng `Rc<RefCell<T>>` để nhiều chỗ cùng giữ và cùng sửa một dữ liệu, nhưng
//! chỉ trong **một** thread. Khi nhiều thread chạy cùng lúc, Rust bắt dùng bản an toàn:
//!
//! | Một thread (Ngày 6) | Nhiều thread (hôm nay) | Khác nhau ở đâu                                    |
//! |---------------------|------------------------|----------------------------------------------------|
//! | `Rc<T>`             | `Arc<T>`               | `Arc` đếm số chủ bằng phép toán an toàn cho thread |
//! | `RefCell<T>`        | `Mutex<T>`             | Thread khác đang giữ khóa thì **chờ**, không panic |
//!
//! `.lock()` trả `Result`: nó chỉ lỗi khi một thread khác **panic trong lúc giữ khóa**
//! (dữ liệu bên trong có thể đang dở dang). Hôm nay được viết `.lock().unwrap()`;
//! server thật thường làm như vậy luôn, vì panic lúc giữ khóa đã là lỗi nghiêm trọng.
//!
//! Một server axum chạy request trên nhiều thread. `State` của axum chứa pool DB,
//! client Redis... bọc trong `Arc` để mọi request dùng chung (từ Ngày 16).
//!
//! THỨ TỰ LÀM:
//!   1. `count_with_threads`      → cargo test counts_from
//!   2. `parallel_sum`            → cargo test parallel_sum
//!   3. `uppercase_in_parallel`   → cargo test uppercases
//!
//!   Cuối cùng: cargo test threads

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// MỤC ĐÍCH: `threads` thread cùng tăng **một** bộ đếm, mỗi thread `per_thread` lần.
///
/// VIỆC CẦN LÀM:
///   1. Tạo bộ đếm dùng chung: `let counter = Arc::new(Mutex::new(0u64));`
///   2. Tạo một `Vec` rỗng để giữ các "handle" (tay cầm) của thread.
///   3. Lặp `threads` lần. Mỗi lần:
///      a. `let c = Arc::clone(&counter);` (bản `Arc` riêng cho thread này)
///      b. `let handle = thread::spawn(move || { ... });`, bên trong `{ ... }`:
///      lặp `per_thread` lần, mỗi lần `*c.lock().unwrap() += 1;`
///      c. Đưa `handle` vào `Vec`.
///   4. Chờ mọi thread xong: với từng handle, gọi `handle.join().unwrap();`
///   5. Trả giá trị cuối: `*counter.lock().unwrap()`.
///
/// VÍ DỤ: `count_with_threads(8, 10_000)` → `80_000`. Luôn đúng, không bao giờ thiếu.
///
/// VÌ SAO `move`: thread có thể chạy lâu hơn hàm đã tạo ra nó, nên phải lấy luôn `c`
///   (như `percent_off` của Ngày 6).
///
/// TEST: `counts_from_many_threads_without_losing_any`
pub fn count_with_threads(threads: usize, per_thread: u64) -> u64 {
    let counter = Arc::new(Mutex::new(0u64));
    let mut vec_list = vec![];
    for _ in 0..threads {
        let c = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..per_thread {
                *c.lock().unwrap() += 1;
            }
        });
        vec_list.push(handle);
    }
    for handle in vec_list {
        handle.join().unwrap();
    }
    *counter.lock().unwrap()
}

/// MỤC ĐÍCH: tính tổng một danh sách lớn bằng nhiều thread, mỗi thread một phần.
///
/// VIỆC CẦN LÀM:
///   1. `workers == 0` thì coi như 1. Danh sách rỗng thì trả 0.
///   2. Kích thước mỗi phần: `let size = numbers.len().div_ceil(workers);`
///      (chia rồi làm tròn **lên**: 10 số, 3 thread → mỗi phần 4 số: [4, 4, 2]).
///   3. Dùng `thread::scope`:
///      ```text
///      thread::scope(|s| {
///          let handles: Vec<_> = numbers
///              .chunks(size)                                  // chia thành các phần
///              .map(|part| s.spawn(move || part.iter().sum::<u64>()))  // mỗi phần một thread
///              .collect();                                    // tạo HẾT thread trước...
///          handles.into_iter().map(|h| h.join().unwrap()).sum()       // ...rồi mới chờ
///      })
///      ```
///
/// VỀ `thread::scope`: mọi thread tạo trong `scope` chắc chắn kết thúc trước khi `scope`
///   trả về, nên thread được **mượn** `numbers` mà không cần `Arc`.
///
/// CẠM BẪY: nếu viết `.map(spawn).map(join)` trong cùng một chuỗi (không `collect` ở giữa),
///   iterator chạy lười: tạo thread 1, chờ thread 1 xong, rồi mới tạo thread 2... Kết quả
///   vẫn đúng, nhưng các thread chạy **lần lượt**, không còn song song.
///
/// VÍ DỤ: `parallel_sum(&[1, 2, ..., 1000], 3)` → `500_500`
///
/// TEST: `parallel_sum_matches_the_simple_sum`, `parallel_sum_of_nothing_is_zero`
pub fn parallel_sum(numbers: &[u64], workers: usize) -> u64 {
    if numbers.is_empty() {
        return 0;
    }
    let workers = workers.max(1);
    thread::scope(|s| {
        let handles: Vec<_> = numbers
            .chunks(numbers.len().div_ceil(workers))
            .map(|part| s.spawn(move || part.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// MỤC ĐÍCH: mỗi từ được một thread viết hoa; các thread gửi kết quả về qua một channel.
///
/// VIỆC CẦN LÀM:
///   1. Tạo channel: `let (tx, rx) = mpsc::channel();`
///      `tx` là đầu gửi (nhân bản được), `rx` là đầu nhận (chỉ một).
///   2. Với mỗi từ trong `words`:
///      `let tx = tx.clone();` rồi `thread::spawn(move || tx.send(word.to_uppercase()).unwrap());`
///   3. **Hủy đầu gửi gốc**: `drop(tx);`
///   4. Nhận hết: `let mut out: Vec<String> = rx.into_iter().collect();`
///   5. Các thread xong theo thứ tự bất kỳ, nên sắp xếp `out` rồi trả về.
///
/// VÌ SAO BƯỚC 3: `rx.into_iter()` chỉ dừng khi **mọi** đầu gửi đã bị hủy. Quên `drop(tx)`
///   thì đầu gửi gốc vẫn còn, `rx` chờ mãi: **test treo, không bao giờ xong**.
///   Gặp trường hợp đó thì nhấn Ctrl-C và kiểm tra lại bước 3.
///   (Server thật cũng có lỗi kiểu này: một worker chờ mãi một việc không bao giờ tới.)
///
/// VÍ DỤ: `["sữa", "an", "bình"]` → `["AN", "BÌNH", "SỮA"]`
///
/// TEST: `uppercases_every_word_in_parallel`
pub fn uppercase_in_parallel(words: Vec<String>) -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    for word in words {
        let tx = tx.clone();
        thread::spawn(move || tx.send(word.to_uppercase()).unwrap());
    }
    drop(tx);
    let mut out: Vec<String> = rx.into_iter().collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_from_many_threads_without_losing_any() {
        assert_eq!(count_with_threads(8, 10_000), 80_000);
        assert_eq!(count_with_threads(1, 5), 5);
        assert_eq!(count_with_threads(0, 5), 0);
    }

    #[test]
    fn parallel_sum_matches_the_simple_sum() {
        let numbers: Vec<u64> = (1..=1000).collect();
        for workers in [1, 2, 3, 8, 2000] {
            assert_eq!(
                parallel_sum(&numbers, workers),
                500_500,
                "workers = {workers}"
            );
        }
        assert_eq!(parallel_sum(&[5, 6], 0), 11);
    }

    #[test]
    fn parallel_sum_of_nothing_is_zero() {
        assert_eq!(parallel_sum(&[], 4), 0);
    }

    #[test]
    fn uppercases_every_word_in_parallel() {
        let words = vec!["sữa".to_string(), "an".to_string(), "bình".to_string()];
        assert_eq!(uppercase_in_parallel(words), vec!["AN", "BÌNH", "SỮA"]);
        assert_eq!(uppercase_in_parallel(vec![]), Vec::<String>::new());
    }

    #[test]
    fn rc_cannot_cross_threads() {
        // Bài đọc. Bỏ `//` ở hai dòng dưới: compiler báo gì? Ghi vào BAO_CAO.md rồi để lại `//`.
        // let shared = std::rc::Rc::new(5);
        // thread::spawn(move || println!("{shared}")).join().unwrap();
    }
}
