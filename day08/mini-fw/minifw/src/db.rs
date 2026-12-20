//! Một "database" trong bộ nhớ: các dòng có bảng, chủ sở hữu, nội dung. ĐÃ VIẾT SẴN, chỉ đọc.
//! (Ngày 25 trở đi dùng PostgreSQL thật.)

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: u64,
    pub table: &'static str,
    pub owner: u64,
    pub text: String,
}

#[derive(Debug, Default)]
pub struct Db {
    next_id: u64,
    rows: Vec<Row>,
}

impl Db {
    /// Thêm một dòng, trả id mới (bắt đầu từ 1, không bao giờ dùng lại).
    pub fn insert(&mut self, table: &'static str, owner: u64, text: &str) -> u64 {
        self.next_id += 1;
        self.rows.push(Row {
            id: self.next_id,
            table,
            owner,
            text: text.to_string(),
        });
        self.next_id
    }

    /// Các dòng của `owner` trong `table`, theo thứ tự thêm vào.
    pub fn list(&self, table: &str, owner: u64) -> Vec<&Row> {
        self.rows
            .iter()
            .filter(|r| r.table == table && r.owner == owner)
            .collect()
    }

    /// Xóa mọi dòng của `owner` trong `table`, trả số dòng đã xóa.
    pub fn delete_owner(&mut self, table: &str, owner: u64) -> usize {
        let before = self.rows.len();
        self.rows.retain(|r| !(r.table == table && r.owner == owner));
        before - self.rows.len()
    }
}
