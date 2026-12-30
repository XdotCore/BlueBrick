pub use const_format::assertcp_eq;

#[macro_export]
macro_rules! assert_struct_size {
    ($struct_type:ty, $size:literal) => {
        const _: () = {
            const size: usize = $size;
            const actual_size: usize = std::mem::size_of::<$struct_type>();
            $crate::asserts::assertcp_eq!($size as usize, actual_size, "Type {}::{} expected size of {} bytes, but is actually {}", module_path!(), stringify!($struct_type), size, actual_size);
        };
    };
}

#[macro_export]
macro_rules! assert_field_offset {
    ($struct_type:ty, $field:expr, $offset:literal) => {
        const _: () = {
            const offset: usize = $offset;
            const actual_offset: usize = std::mem::offset_of!($struct_type, $field);
            $crate::asserts::assertcp_eq!($offset as usize, actual_offset, "Field {}::{}.{} expected offset of {} bytes, but is actually {}", module_path!(), stringify!($struct_type), stringify!($field), offset, actual_offset);
        };
    };
}

#[macro_export]
macro_rules! assert_struct_layout {
    ($struct_type:ty, size = $struct_size:literal, $($field_offset:literal = $field:expr),* $(,)?) => {
        $crate::assert_struct_size!($struct_type, $struct_size);
        $($crate::assert_field_offset!($struct_type, $field, $field_offset);)*
    };
}
