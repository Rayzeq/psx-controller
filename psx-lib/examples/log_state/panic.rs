use crate::{println, serial};

#[inline(never)]
#[panic_handler]
fn panic(info: &::core::panic::PanicInfo) -> ! {
    serial::flush();
    println!("Panic!");

    // if let Some(location) = info.location() {
    //     println!(
    //         "Panic at {}:{}:{}",
    //         location.file(),
    //         location.line(),
    //         location.column()
    //     );
    // }

    // if let Some(message) = info.message() {
    //     println!("{}", message);
    // }

    loop {}
}
