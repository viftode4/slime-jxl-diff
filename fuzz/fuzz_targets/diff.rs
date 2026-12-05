#![no_main]
use libfuzzer_sys::fuzz_target;
use jpegxl_rs::decode::{PixelFormat, Endianness};
use image::{ImageDecoder, DynamicImage};
fn log(s: &str) { if std::env::var("JD_LOG").is_ok() { eprintln!("{s}"); } }
fuzz_target!(|d: &[u8]| {
    if d.len() < 4 { return; }
    let rs = (|| -> Result<(u32,u32,Vec<u8>), String> {
        let dec = jxl_image_rs_integration::JxlDecoder::new(std::io::Cursor::new(d)).map_err(|e| e.to_string())?;
        let (w,h) = dec.dimensions();
        if (w as u64)*(h as u64) > 4_000_000 { return Err("big".into()); }
        let img = DynamicImage::from_decoder(dec).map_err(|e| e.to_string())?;
        let r = img.to_rgba8();
        Ok((r.width(), r.height(), r.into_raw()))
    })();
    let c = (|| -> Result<(u32,u32,Vec<u8>), String> {
        let dec = jpegxl_rs::decoder_builder()
            .pixel_format(PixelFormat{num_channels:4, endianness: Endianness::Native, align:0})
            .build().map_err(|e| e.to_string())?;
        let (m, px) = dec.decode_with::<u8>(d).map_err(|e| e.to_string())?;
        Ok((m.width, m.height, px))
    })();
    match (&rs, &c) {
        (Ok(a), Ok(b)) => {
            if (a.0,a.1) != (b.0,b.1) && (a.0,a.1) != (b.1,b.0) { panic!("DIM MISMATCH rs {}x{} c {}x{}", a.0,a.1,b.0,b.1); }
            if (a.0,a.1) == (b.0,b.1) && a.2.len()==b.2.len() && !a.2.is_empty() {
                let sum: u64 = a.2.iter().zip(&b.2).map(|(x,y)| (*x as i32 - *y as i32).unsigned_abs() as u64).sum();
                let avg = sum as f64 / a.2.len() as f64;
                if avg > 8.0 { panic!("PIXEL MISMATCH avg {avg}"); }
            }
        }
        (Ok(_), Err(e)) => log(&format!("rs ok, c err: {e}")),
        (Err(e), Ok(_)) if e != "big" => log(&format!("rs err: {e}, c ok")),
        _ => {}
    }
});
