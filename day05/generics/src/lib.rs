//! Ngày 5: generic, trait, lifetime.
//!
//! Bài 1: clock.rs      Cache của Ngày 2, test điều khiển được thời gian nhờ trait `Clock`
//! Bài 2: priced.rs     generic (`<T: Priced>`) và `dyn Priced`: khi nào dùng cái nào
//! Bài 3: lifetimes.rs  hàm trả về tham chiếu: chỉ cho compiler biết tham chiếu sống bao lâu

pub mod clock;

// Bỏ `//` ở từng dòng khi bắt đầu bài tương ứng.
// pub mod priced;
// pub mod lifetimes;
