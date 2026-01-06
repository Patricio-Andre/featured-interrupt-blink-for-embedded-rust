// there is no common code YET!#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    defmt::error!("Error type: {}", _info);
    loop {}
}