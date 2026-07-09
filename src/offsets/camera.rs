pub mod camera {
    pub const type_info_rva: usize = 0xFC68100;
    pub const static_feilds: usize = 0xB8; // (type_info + 0xB8)
    pub const intance: usize = 0x38; // (static_feilds + 0x8)
    pub const native_cam: usize = 0x10;

    pub mod native {
        pub const world_to_camera_matrix: usize = 0x70; // [f32; 16], col major
        pub const projection_matrix: usize = 0x18C; // [f32; 16]
        pub const position: usize = 0x444; // Vec3
        pub const aspect: usize = 0x4E0; // f32
        pub const fov: usize = 0x170; // f32 (fov hack)
        pub const culling_mask: usize = 0x42C; // u32 (layer removal)
    }
}
