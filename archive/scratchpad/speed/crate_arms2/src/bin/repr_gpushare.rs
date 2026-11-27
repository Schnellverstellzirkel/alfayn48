//! repr_gpushare (data agent, 2026-11-22): can two processes share one copy of the network on the card (CUDA IPC)?
//!   repr_gpushare serve MIB HANDLE STOP   allocate MIB MiB, fill it with a known pattern, write the IPC handle to
//!                                         HANDLE, keep the memory until the file STOP exists
//!   repr_gpushare open HANDLE MIB         open the handle in this process, read the memory back, check the pattern
//!   repr_gpushare servenet NET HANDLE STOP  the weights of NET (file order) on the card, shared the same way
//!   repr_gpushare opennet HANDLE NET      read the shared weights back and compare them with the file, bit for bit
use g2048::cuda::Cuda;
use g2048::repr_gpushare::{close_handle, get_handle, open_handle, read_handle, write_handle, write_handle_v};

fn wait_stop(stop: &str) { while !std::path::Path::new(stop).exists() { std::thread::sleep(std::time::Duration::from_millis(200)); } }
fn gpu_mem() -> String { std::process::Command::new("nvidia-smi").args(["--query-gpu=memory.used", "--format=csv,noheader"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default() }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cu = Cuda::open().expect("cuda");
    let t0 = std::time::Instant::now();
    match a[1].as_str() {
        "serve" => {
            let n = a[2].parse::<usize>().unwrap() << 18;   // u32 words
            let p = cu.alloc(4 * n).unwrap(); let v: Vec<u32> = (0..n as u32).map(|i| i.wrapping_mul(2654435761)).collect(); cu.upload(p, &v).unwrap();
            let h = get_handle(p).unwrap(); write_handle(&a[3], &h, 4 * n).unwrap();
            println!("serve: {} MiB at {p:#x}, handle written ({:.2} s), card {}", a[2], t0.elapsed().as_secs_f64(), gpu_mem());
            wait_stop(&a[4]); let _ = std::fs::remove_file(&a[3]); cu.free(p); println!("serve: handle removed, freed");
        }
        "open" => {
            let (h, bytes, _) = read_handle(&a[2]).unwrap(); let p = open_handle(h).unwrap();
            let mut v = vec![0u32; bytes / 4]; let t1 = std::time::Instant::now(); cu.download(p, &mut v).unwrap();
            let bad = v.iter().enumerate().filter(|(i, &x)| x != (*i as u32).wrapping_mul(2654435761)).count();
            println!("open: mapped at {p:#x}, {} MiB read in {:.3} s, {bad} words wrong, card {}", bytes >> 20, t1.elapsed().as_secs_f64(), gpu_mem());
            close_handle(p); if bad > 0 { std::process::exit(1); }
        }
        "servenet" => {
            use std::os::unix::fs::FileExt;
            let f = std::fs::File::open(&a[2]).unwrap(); let bytes = f.metadata().unwrap().len() as usize;
            let p = cu.alloc(bytes).unwrap(); let n = 1usize << 24; let mut buf = vec![0f32; n];
            let mut off = 0usize;
            while off < bytes { let k = (bytes - off).min(4 * n);
                let b = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, k) }; f.read_exact_at(b, off as u64).unwrap();
                cu.upload(p + off as u64, &buf[..k / 4]).unwrap(); off += k; }
            extern "C" { fn posix_fadvise(fd: i32, off: i64, len: i64, adv: i32) -> i32; }
            unsafe { posix_fadvise(std::os::unix::io::AsRawFd::as_raw_fd(&f), 0, 0, 4); }   // POSIX_FADV_DONTNEED
            // read the card copy back against the file once, so clients can check a sample (repr_gpushare.rs, handle flag)
            let mut back = vec![0f32; n]; let mut off = 0usize; let mut bad = 0usize;
            while off < bytes { let k = (bytes - off).min(4 * n);
                let b = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, k) }; f.read_exact_at(b, off as u64).unwrap();
                cu.download(p + off as u64, &mut back[..k / 4]).unwrap();
                bad += buf[..k / 4].iter().zip(&back[..k / 4]).filter(|(x, y)| x.to_bits() != y.to_bits()).count(); off += k; }
            unsafe { posix_fadvise(std::os::unix::io::AsRawFd::as_raw_fd(&f), 0, 0, 4); }
            assert!(bad == 0, "servenet: {bad} weights on the card differ from {} after the upload", a[2]);
            let h = get_handle(p).unwrap(); write_handle_v(&a[3], &h, bytes, true).unwrap();
            println!("servenet: {} ({} MiB) on the card in {:.1} s, card {}", a[2], bytes >> 20, t0.elapsed().as_secs_f64(), gpu_mem());
            wait_stop(&a[4]); let _ = std::fs::remove_file(&a[3]); let _ = std::fs::remove_file(format!("{}.verified", a[3])); cu.free(p); println!("servenet: handle removed, freed");
        }
        "opennet" => {
            let (h, bytes, _) = read_handle(&a[2]).unwrap(); let p = open_handle(h).unwrap(); let w = g2048::repr_netovl::map_f32(&a[3]);
            assert_eq!(bytes, 4 * w.len(), "the shared weights have another size");
            let n = 1usize << 24; let mut buf = vec![0f32; n]; let mut bad = 0usize;
            for k in 0..w.len() / n { cu.download(p + (4 * k * n) as u64, &mut buf).unwrap(); bad += buf.iter().zip(&w[k * n..(k + 1) * n]).filter(|(x, y)| x.to_bits() != y.to_bits()).count(); }
            println!("opennet: {} MiB compared in {:.1} s, {bad} weights differ, card {}", bytes >> 20, t0.elapsed().as_secs_f64(), gpu_mem());
            close_handle(p); if bad > 0 { std::process::exit(1); }
        }
        _ => { eprintln!("usage: see the head of src/bin/repr_gpushare.rs"); std::process::exit(2); }
    }
}
