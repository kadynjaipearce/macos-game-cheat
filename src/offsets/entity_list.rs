pub mod base_networkable {
    pub const type_info: usize = 0xFC72970;
    pub const static_feilds: usize = 0xB8; // (type_info + 0xB8)
    pub const wrapper_one: usize = 0x8; // (static_feilds + 0x8)
    pub const hv_one: usize = 0x18; // encrypted (wrapper + 0x18)

    // cipher 1
    pub fn decrypt_bn_entities() {
        unimplemented!()
    }

    // EntityRealm*
    pub fn resolve_tagged_handle() {
        unimplemented!()
    }

    pub const parent: usize = 0x10;
    pub const hv_two: usize = 0x18;

    // cipher2 = decrypt_bn_entit(hv_two)
    pub fn decrypt_bn_entity() {
        unimplemented!()
    }
    // list_dict = resolve_tagged_handle(cipher2)

    pub const buffer_list: usize = 0x20; // (list_dict + 0x20)
    pub const array: usize = 0x10; // (buffer_list + 0x10)
    pub const count: usize = 0x18; // (buffer_list + 0x18)

    // for i in 0..count:
    //  entity[i] = read_memory<usize>(array 0x28 + i * 8) plain ptr no decrypt
}
