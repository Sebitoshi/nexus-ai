#![cfg_attr(not(test), no_std)]
use core::ffi::c_void;
type Ptr = *mut c_void;

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn hilos(permiso: bool, nucleos: i32, libres: i32, limite: i32) -> i32 {
    if !permiso || nucleos < 2 || !(256..=1024).contains(&limite) || libres < limite + 512 {
        return 0;
    }
    if limite >= 512 && nucleos >= 6 {
        2
    } else {
        1
    }
}

#[no_mangle]
pub extern "C" fn Java_ai_nexus_Main_hilos(
    _: Ptr,
    _: Ptr,
    permiso: u8,
    nucleos: i32,
    libres: i32,
    limite: i32,
) -> i32 {
    hilos(permiso != 0, nucleos, libres, limite)
}

#[cfg(not(test))]
unsafe extern "C" {
    fn ggml_backend_cpu_init() -> Ptr;
    fn ggml_backend_get_device(backend: Ptr) -> Ptr;
    fn ggml_backend_rpc_start_server(
        endpoint: *const u8,
        cache: *const u8,
        threads: usize,
        count: usize,
        devices: *mut Ptr,
    );
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn Java_ai_nexus_Worker_iniciar(
    _: Ptr,
    _: Ptr,
    permiso: u8,
    threads: i32,
    port: i32,
) {
    if permiso == 0 || !(1..=2).contains(&threads) || !(10000..=65535).contains(&port) {
        return;
    }
    let mut endpoint = *b"127.0.0.1:00000\0";
    let mut n = port;
    for i in (10..15).rev() {
        endpoint[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    // El proceso dedicado conserva el backend mientras dura la sesión.
    unsafe {
        let cpu = ggml_backend_cpu_init();
        if cpu.is_null() {
            return;
        }
        let mut dev = ggml_backend_get_device(cpu);
        if !dev.is_null() {
            ggml_backend_rpc_start_server(
                endpoint.as_ptr(),
                core::ptr::null(),
                threads as usize,
                1,
                &mut dev,
            );
        }
    }
}

#[test]
fn permiso_y_reserva() {
    assert_eq!(hilos(false, 8, 4096, 512), 0);
    assert_eq!(hilos(true, 8, 900, 512), 0);
    assert_eq!(hilos(true, 4, 1024, 256), 1);
    assert_eq!(hilos(true, 8, 4096, 512), 2);
}
