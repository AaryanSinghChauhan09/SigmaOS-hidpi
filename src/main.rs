#![forbid(unsafe_code)]
use std::env;

fn main() {
    let _ = env::args();
    let r = hidpi::collect();
    println!("session={:?}", r.session_type);
    println!("xft_dpi={:?} text_scaling={:?}", r.xft_dpi, r.text_scaling);
    println!(
        "qt_scale={:?} qt_auto={:?} gdk_scale={:?} gdk_dpi={:?}",
        r.qt_scale, r.qt_auto, r.gdk_scale, r.gdk_dpi_scale
    );
    println!("effective_scale={:.2}", hidpi::effective_scale(&r));
    for f in &r.findings {
        println!("finding: {f}");
    }
    if r.findings.is_empty() {
        println!("no scaling issues detected");
    }
}
