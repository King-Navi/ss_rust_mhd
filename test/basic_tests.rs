use mhd_file::*;

#[test]
pub fn return_header() -> std::io::Result<()> {
    let hdr = read::reader::read_mhd_header(
        "/home/ivan/Documents/UV/SS/ProstateMR/Databases/Promise12/training_data/Case00_segmentation.mhd",
    )?;
    println!("{:#?}", hdr);

    // Ejemplo: decidir endianness
    let big_endian = hdr
        .element_byte_order_msb
        .or(hdr.binary_data_byte_order_msb)
        .unwrap_or(false);
    println!("Big endian: {big_endian}");
    Ok(())
}

#[test]
pub fn paniccc(){
    panic!("Make this test fail");
}