use super::Platform;

pub struct EncodingRecord {
    #[allow(dead_code)]
    pub platform_id: Platform,
    #[allow(dead_code)]
    pub encoding_id: u16,
    #[allow(dead_code)]
    pub subtable_offset: u32,
}
