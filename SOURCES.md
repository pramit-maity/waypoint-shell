**0.6.0 platform views** use the MIT-licensed webview2-com Rust bindings on Windows and link to system WebKitGTK 4.1, GTK 3 and X11 on Linux. The integrated distribution includes [notices](https://github.com/pramit-maity/waypoint-browser/blob/0.6.0/installer/COMPATIBILITY-NOTICES.txt). The embedded helper has its own [lockfile](site-view/Cargo.lock).

GPUI 0.3.0 provides the desktop and input example. The input adaptation is in [input.rs](src/input.rs). See [additional notices](../../installer/GPUI-NOTICES.txt) and [GPUI license](src/GPUI-LICENSE.txt). The original component inventory follows.

# Sources and acknowledgments

The navigation controller, native window controls, networking adapter, rendering adapter, built-in pages and checks are implemented in Rust. The stand-alone preview uses eframe and egui, winit, Blitz, Stylo, Parley, Vello CPU, ureq, rustls with the RustCrypto provider, and the URL crate. The CSS pages and original landscape illustration are built into the executable. No code from Components 1 through 8 is linked.

The target lists include normal and build dependencies. Crate notices and license files are copied from the corresponding published packages where included. For packages without an embedded license file, see their registry links and the standard license texts.

| Package | Declared license | Files |
| --- | --- | --- |
| [ab_glyph 0.2.33](https://crates.io/crates/ab_glyph/0.2.33) | Apache-2.0 | [Files](notices/ab_glyph-0.2.33/) |
| [ab_glyph_rasterizer 0.1.10](https://crates.io/crates/ab_glyph_rasterizer/0.1.10) | Apache-2.0 | [Files](notices/ab_glyph_rasterizer-0.1.10/) |
| [adler2 2.0.1](https://crates.io/crates/adler2/2.0.1) | 0BSD OR MIT OR Apache-2.0 | [Files](notices/adler2-2.0.1/) |
| [aead 0.6.1](https://crates.io/crates/aead/0.6.1) | MIT OR Apache-2.0 | [Files](notices/aead-0.6.1/) |
| [aes 0.9.4](https://crates.io/crates/aes/0.9.4) | MIT OR Apache-2.0 | [Files](notices/aes-0.9.4/) |
| [aes-gcm 0.11.1](https://crates.io/crates/aes-gcm/0.11.1) | Apache-2.0 OR MIT | [Files](notices/aes-gcm-0.11.1/) |
| [ahash 0.8.17](https://crates.io/crates/ahash/0.8.17) | MIT OR Apache-2.0 | [Files](notices/ahash-0.8.17/) |
| [alloc-no-stdlib 2.0.4](https://crates.io/crates/alloc-no-stdlib/2.0.4) | BSD-3-Clause | [Files](notices/alloc-no-stdlib-2.0.4/) |
| [alloc-stdlib 0.2.4](https://crates.io/crates/alloc-stdlib/0.2.4) | BSD-3-Clause | [Files](notices/alloc-stdlib-0.2.4/) |
| [allocator-api2 0.2.22](https://crates.io/crates/allocator-api2/0.2.22) | MIT OR Apache-2.0 | [Files](notices/allocator-api2-0.2.22/) |
| [anyrender 0.16.0](https://crates.io/crates/anyrender/0.16.0) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [anyrender_svg 0.17.0](https://crates.io/crates/anyrender_svg/0.17.0) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [anyrender_vello_cpu 0.20.0](https://crates.io/crates/anyrender_vello_cpu/0.20.0) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [app_units 0.7.8](https://crates.io/crates/app_units/0.7.8) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [arboard 3.7.0](https://crates.io/crates/arboard/3.7.0) | MIT OR Apache-2.0 | [Files](notices/arboard-3.7.0/) |
| [arrayref 0.3.9](https://crates.io/crates/arrayref/0.3.9) | BSD-2-Clause | [Files](notices/arrayref-0.3.9/) |
| [arrayvec 0.7.9](https://crates.io/crates/arrayvec/0.7.9) | MIT OR Apache-2.0 | [Files](notices/arrayvec-0.7.9/) |
| [as-raw-xcb-connection 1.0.1](https://crates.io/crates/as-raw-xcb-connection/1.0.1) | MIT OR Apache-2.0 | [Files](notices/as-raw-xcb-connection-1.0.1/) |
| [atomic_refcell 0.1.14](https://crates.io/crates/atomic_refcell/0.1.14) | Apache-2.0 OR MIT | [Files](notices/atomic_refcell-0.1.14/) |
| [autocfg 1.5.2](https://crates.io/crates/autocfg/1.5.2) | Apache-2.0 OR MIT | [Files](notices/autocfg-1.5.2/) |
| [base16ct 1.0.0](https://crates.io/crates/base16ct/1.0.0) | Apache-2.0 OR MIT | [Files](notices/base16ct-1.0.0/) |
| [base64 0.23.1](https://crates.io/crates/base64/0.23.1) | MIT OR Apache-2.0 | [Files](notices/base64-0.23.1/) |
| [base64ct 1.8.3](https://crates.io/crates/base64ct/1.8.3) | Apache-2.0 OR MIT | [Files](notices/base64ct-1.8.3/) |
| [bitflags 2.13.2](https://crates.io/crates/bitflags/2.13.2) | MIT OR Apache-2.0 | [Files](notices/bitflags-2.13.2/) |
| [blitz-dom 0.3.0-beta.8](https://crates.io/crates/blitz-dom/0.3.0-beta.8) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [blitz-html 0.3.0-beta.8](https://crates.io/crates/blitz-html/0.3.0-beta.8) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [blitz-paint 0.3.0-beta.8](https://crates.io/crates/blitz-paint/0.3.0-beta.8) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [blitz-traits 0.3.0-beta.8](https://crates.io/crates/blitz-traits/0.3.0-beta.8) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [block-buffer 0.12.3](https://crates.io/crates/block-buffer/0.12.3) | MIT OR Apache-2.0 | [Files](notices/block-buffer-0.12.3/) |
| [brotli-decompressor 5.0.3](https://crates.io/crates/brotli-decompressor/5.0.3) | BSD-3-Clause/MIT | [Files](notices/brotli-decompressor-5.0.3/) |
| [bytemuck 1.25.2](https://crates.io/crates/bytemuck/1.25.2) | Zlib OR Apache-2.0 OR MIT | [Files](notices/bytemuck-1.25.2/) |
| [bytemuck_derive 1.12.1](https://crates.io/crates/bytemuck_derive/1.12.1) | Zlib OR Apache-2.0 OR MIT | [Files](notices/bytemuck_derive-1.12.1/) |
| [byteorder 1.5.1](https://crates.io/crates/byteorder/1.5.1) | Unlicense OR MIT | [Files](notices/byteorder-1.5.1/) |
| [byteorder-lite 0.1.0](https://crates.io/crates/byteorder-lite/0.1.0) | Unlicense OR MIT | [Files](notices/byteorder-lite-0.1.0/) |
| [bytes 1.12.2](https://crates.io/crates/bytes/1.12.2) | MIT | [Files](notices/bytes-1.12.2/) |
| [calloop 0.13.0](https://crates.io/crates/calloop/0.13.0) | MIT | [Files](notices/calloop-0.13.0/) |
| [calloop 0.14.5](https://crates.io/crates/calloop/0.14.5) | MIT | [Files](notices/calloop-0.14.5/) |
| [calloop-wayland-source 0.4.2](https://crates.io/crates/calloop-wayland-source/0.4.2) | MIT | [Files](notices/calloop-wayland-source-0.4.2/) |
| [cc 1.16.0](https://crates.io/crates/cc/1.16.0) | MIT OR Apache-2.0 | [Files](notices/cc-1.16.0/) |
| [cfg-if 1.0.5](https://crates.io/crates/cfg-if/1.0.5) | MIT OR Apache-2.0 | [Files](notices/cfg-if-1.0.5/) |
| [cfg_aliases 0.2.2](https://crates.io/crates/cfg_aliases/0.2.2) | MIT | [Files](notices/cfg_aliases-0.2.2/) |
| [chacha20 0.10.2](https://crates.io/crates/chacha20/0.10.2) | MIT OR Apache-2.0 | [Files](notices/chacha20-0.10.2/) |
| [chacha20poly1305 0.11.0](https://crates.io/crates/chacha20poly1305/0.11.0) | Apache-2.0 OR MIT | [Files](notices/chacha20poly1305-0.11.0/) |
| [cipher 0.5.3](https://crates.io/crates/cipher/0.5.3) | MIT OR Apache-2.0 | [Files](notices/cipher-0.5.3/) |
| [clipboard-win 5.5.1](https://crates.io/crates/clipboard-win/5.5.1) | BSL-1.0 | [Text](notices/standard/BSL-1.0.txt) |
| [cmov 0.5.4](https://crates.io/crates/cmov/0.5.4) | Apache-2.0 OR MIT | [Files](notices/cmov-0.5.4/) |
| [color 0.3.3](https://crates.io/crates/color/0.3.3) | Apache-2.0 OR MIT | [Files](notices/color-0.3.3/) |
| [color_quant 1.1.0](https://crates.io/crates/color_quant/1.1.0) | MIT | [Files](notices/color_quant-1.1.0/) |
| [const-oid 0.10.3](https://crates.io/crates/const-oid/0.10.3) | Apache-2.0 OR MIT | [Files](notices/const-oid-0.10.3/) |
| [core_detect 1.0.0](https://crates.io/crates/core_detect/1.0.0) | MIT/Apache-2.0 | [Files](notices/core_detect-1.0.0/) |
| [core_maths 0.1.1](https://crates.io/crates/core_maths/0.1.1) | MIT | [Files](notices/core_maths-0.1.1/) |
| [cpubits 0.1.1](https://crates.io/crates/cpubits/0.1.1) | MIT OR Apache-2.0 | [Files](notices/cpubits-0.1.1/) |
| [cpufeatures 0.3.2](https://crates.io/crates/cpufeatures/0.3.2) | MIT OR Apache-2.0 | [Files](notices/cpufeatures-0.3.2/) |
| [crc32fast 1.5.6](https://crates.io/crates/crc32fast/1.5.6) | MIT OR Apache-2.0 | [Files](notices/crc32fast-1.5.6/) |
| [crossbeam-deque 0.8.8](https://crates.io/crates/crossbeam-deque/0.8.8) | MIT OR Apache-2.0 | [Files](notices/crossbeam-deque-0.8.8/) |
| [crossbeam-epoch 0.9.21](https://crates.io/crates/crossbeam-epoch/0.9.21) | MIT OR Apache-2.0 | [Files](notices/crossbeam-epoch-0.9.21/) |
| [crossbeam-utils 0.8.23](https://crates.io/crates/crossbeam-utils/0.8.23) | MIT OR Apache-2.0 | [Files](notices/crossbeam-utils-0.8.23/) |
| [crypto-bigint 0.7.12](https://crates.io/crates/crypto-bigint/0.7.12) | Apache-2.0 OR MIT | [Files](notices/crypto-bigint-0.7.12/) |
| [crypto-common 0.2.2](https://crates.io/crates/crypto-common/0.2.2) | MIT OR Apache-2.0 | [Files](notices/crypto-common-0.2.2/) |
| [crypto-primes 0.7.2](https://crates.io/crates/crypto-primes/0.7.2) | Apache-2.0 OR MIT | [Files](notices/crypto-primes-0.7.2/) |
| [cssparser 0.38.0](https://crates.io/crates/cssparser/0.38.0) | MPL-2.0 | [Files](notices/cssparser-0.38.0/) |
| [cssparser-macros 0.7.1](https://crates.io/crates/cssparser-macros/0.7.1) | MPL-2.0 | [Files](notices/cssparser-macros-0.7.1/) |
| [ctr 0.10.1](https://crates.io/crates/ctr/0.10.1) | MIT OR Apache-2.0 | [Files](notices/ctr-0.10.1/) |
| [ctutils 0.4.9](https://crates.io/crates/ctutils/0.4.9) | Apache-2.0 OR MIT | [Files](notices/ctutils-0.4.9/) |
| [cursor-icon 1.2.0](https://crates.io/crates/cursor-icon/1.2.0) | MIT OR Apache-2.0 OR Zlib | [Files](notices/cursor-icon-1.2.0/) |
| [curve25519-dalek 5.1.0](https://crates.io/crates/curve25519-dalek/5.1.0) | BSD-3-Clause | [Files](notices/curve25519-dalek-5.1.0/) |
| [curve25519-dalek-derive 0.1.1](https://crates.io/crates/curve25519-dalek-derive/0.1.1) | MIT/Apache-2.0 | [Files](notices/curve25519-dalek-derive-0.1.1/) |
| [darling 0.20.11](https://crates.io/crates/darling/0.20.11) | MIT | [Files](notices/darling-0.20.11/) |
| [darling_core 0.20.11](https://crates.io/crates/darling_core/0.20.11) | MIT | [Files](notices/darling_core-0.20.11/) |
| [darling_macro 0.20.11](https://crates.io/crates/darling_macro/0.20.11) | MIT | [Files](notices/darling_macro-0.20.11/) |
| [data-url 0.3.2](https://crates.io/crates/data-url/0.3.2) | MIT OR Apache-2.0 | [Files](notices/data-url-0.3.2/) |
| [debug_timer 0.1.3](https://crates.io/crates/debug_timer/0.1.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [der 0.8.3](https://crates.io/crates/der/0.8.3) | Apache-2.0 OR MIT | [Files](notices/der-0.8.3/) |
| [derive_more 2.1.1](https://crates.io/crates/derive_more/2.1.1) | MIT | [Files](notices/derive_more-2.1.1/) |
| [derive_more-impl 2.1.1](https://crates.io/crates/derive_more-impl/2.1.1) | MIT | [Files](notices/derive_more-impl-2.1.1/) |
| [digest 0.11.3](https://crates.io/crates/digest/0.11.3) | MIT OR Apache-2.0 | [Files](notices/digest-0.11.3/) |
| [displaydoc 0.2.7](https://crates.io/crates/displaydoc/0.2.7) | MIT OR Apache-2.0 | [Files](notices/displaydoc-0.2.7/) |
| [dlib 0.5.3](https://crates.io/crates/dlib/0.5.3) | MIT | [Files](notices/dlib-0.5.3/) |
| [document-features 0.2.12](https://crates.io/crates/document-features/0.2.12) | MIT OR Apache-2.0 | [Files](notices/document-features-0.2.12/) |
| [downcast-rs 1.2.1](https://crates.io/crates/downcast-rs/1.2.1) | MIT/Apache-2.0 | [Files](notices/downcast-rs-1.2.1/) |
| [dpi 0.1.2](https://crates.io/crates/dpi/0.1.2) | Apache-2.0 AND MIT | [Files](notices/dpi-0.1.2/) |
| [dtoa 1.0.11](https://crates.io/crates/dtoa/1.0.11) | MIT OR Apache-2.0 | [Files](notices/dtoa-1.0.11/) |
| [dtoa-short 0.3.5](https://crates.io/crates/dtoa-short/0.3.5) | MPL-2.0 | [Files](notices/dtoa-short-0.3.5/) |
| [ecdsa 0.17.1](https://crates.io/crates/ecdsa/0.17.1) | Apache-2.0 OR MIT | [Files](notices/ecdsa-0.17.1/) |
| [ecolor 0.32.3](https://crates.io/crates/ecolor/0.32.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [ed25519 3.0.0](https://crates.io/crates/ed25519/3.0.0) | Apache-2.0 OR MIT | [Files](notices/ed25519-3.0.0/) |
| [ed25519-dalek 3.0.0](https://crates.io/crates/ed25519-dalek/3.0.0) | BSD-3-Clause | [Files](notices/ed25519-dalek-3.0.0/) |
| [eframe 0.32.3](https://crates.io/crates/eframe/0.32.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [egui 0.32.3](https://crates.io/crates/egui/0.32.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [egui-winit 0.32.3](https://crates.io/crates/egui-winit/0.32.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [egui_glow 0.32.3](https://crates.io/crates/egui_glow/0.32.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [either 1.19.0](https://crates.io/crates/either/1.19.0) | MIT OR Apache-2.0 | [Files](notices/either-1.19.0/) |
| [elliptic-curve 0.14.3](https://crates.io/crates/elliptic-curve/0.14.3) | Apache-2.0 OR MIT | [Files](notices/elliptic-curve-0.14.3/) |
| [emath 0.32.3](https://crates.io/crates/emath/0.32.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [encoding_rs 0.8.44](https://crates.io/crates/encoding_rs/0.8.44) | (Apache-2.0 OR MIT) AND BSD-3-Clause | [Files](notices/encoding_rs-0.8.44/) |
| [epaint 0.32.3](https://crates.io/crates/epaint/0.32.3) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [epaint_default_fonts 0.32.3](https://crates.io/crates/epaint_default_fonts/0.32.3) | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | [Files](notices/epaint_default_fonts-0.32.3/) |
| [equivalent 1.0.3](https://crates.io/crates/equivalent/1.0.3) | Apache-2.0 OR MIT | [Files](notices/equivalent-1.0.3/) |
| [error-code 3.4.0](https://crates.io/crates/error-code/3.4.0) | BSL-1.0 | [Files](notices/error-code-3.4.0/) |
| [etagere 0.3.1](https://crates.io/crates/etagere/0.3.1) | MIT OR Apache-2.0 | [Files](notices/etagere-0.3.1/) |
| [euclid 0.22.14](https://crates.io/crates/euclid/0.22.14) | MIT OR Apache-2.0 | [Files](notices/euclid-0.22.14/) |
| [fastrand 2.5.0](https://crates.io/crates/fastrand/2.5.0) | Apache-2.0 OR MIT | [Files](notices/fastrand-2.5.0/) |
| [fdeflate 0.3.7](https://crates.io/crates/fdeflate/0.3.7) | MIT OR Apache-2.0 | [Files](notices/fdeflate-0.3.7/) |
| [fearless_simd 1.4.0](https://crates.io/crates/fearless_simd/1.4.0) | Apache-2.0 OR MIT | [Files](notices/fearless_simd-1.4.0/) |
| [fearless_simd_macros 0.1.0](https://crates.io/crates/fearless_simd_macros/0.1.0) | Apache-2.0 OR MIT | [Files](notices/fearless_simd_macros-0.1.0/) |
| [ff 0.14.0](https://crates.io/crates/ff/0.14.0) | MIT/Apache-2.0 | [Files](notices/ff-0.14.0/) |
| [filtra_types 0.1.1](https://crates.io/crates/filtra_types/0.1.1) | Apache-2.0 OR MIT | [Files](notices/filtra_types-0.1.1/) |
| [find-msvc-tools 0.1.18](https://crates.io/crates/find-msvc-tools/0.1.18) | MIT OR Apache-2.0 | [Files](notices/find-msvc-tools-0.1.18/) |
| [flate2 1.1.11](https://crates.io/crates/flate2/1.1.11) | MIT OR Apache-2.0 | [Files](notices/flate2-1.1.11/) |
| [float-cmp 0.9.0](https://crates.io/crates/float-cmp/0.9.0) | MIT | [Files](notices/float-cmp-0.9.0/) |
| [fnv 1.0.7](https://crates.io/crates/fnv/1.0.7) | Apache-2.0 / MIT | [Files](notices/fnv-1.0.7/) |
| [foldhash 0.2.0](https://crates.io/crates/foldhash/0.2.0) | Zlib | [Files](notices/foldhash-0.2.0/) |
| [font-types 0.12.7](https://crates.io/crates/font-types/0.12.7) | MIT OR Apache-2.0 | [Files](notices/font-types-0.12.7/) |
| [fontique 0.14.0](https://crates.io/crates/fontique/0.14.0) | Apache-2.0 OR MIT | [Files](notices/fontique-0.14.0/) |
| [form_urlencoded 1.2.3](https://crates.io/crates/form_urlencoded/1.2.3) | MIT OR Apache-2.0 | [Files](notices/form_urlencoded-1.2.3/) |
| [gethostname 1.1.0](https://crates.io/crates/gethostname/1.1.0) | Apache-2.0 | [Files](notices/gethostname-1.1.0/) |
| [getrandom 0.4.4](https://crates.io/crates/getrandom/0.4.4) | MIT OR Apache-2.0 | [Files](notices/getrandom-0.4.4/) |
| [ghash 0.6.0](https://crates.io/crates/ghash/0.6.0) | Apache-2.0 OR MIT | [Files](notices/ghash-0.6.0/) |
| [gif 0.14.2](https://crates.io/crates/gif/0.14.2) | MIT OR Apache-2.0 | [Files](notices/gif-0.14.2/) |
| [gl_generator 0.14.0](https://crates.io/crates/gl_generator/0.14.0) | Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [glifo 0.6.0](https://crates.io/crates/glifo/0.6.0) | Apache-2.0 OR MIT | [Files](notices/glifo-0.6.0/) |
| [glow 0.16.0](https://crates.io/crates/glow/0.16.0) | MIT OR Apache-2.0 OR Zlib | [Files](notices/glow-0.16.0/) |
| [glutin 0.32.3](https://crates.io/crates/glutin/0.32.3) | Apache-2.0 | [Files](notices/glutin-0.32.3/) |
| [glutin-winit 0.5.0](https://crates.io/crates/glutin-winit/0.5.0) | MIT | [Files](notices/glutin-winit-0.5.0/) |
| [glutin_egl_sys 0.7.1](https://crates.io/crates/glutin_egl_sys/0.7.1) | Apache-2.0 | [Files](notices/glutin_egl_sys-0.7.1/) |
| [glutin_glx_sys 0.6.1](https://crates.io/crates/glutin_glx_sys/0.6.1) | Apache-2.0 | [Files](notices/glutin_glx_sys-0.6.1/) |
| [glutin_wgl_sys 0.6.1](https://crates.io/crates/glutin_wgl_sys/0.6.1) | Apache-2.0 | [Files](notices/glutin_wgl_sys-0.6.1/) |
| [group 0.14.0](https://crates.io/crates/group/0.14.0) | MIT/Apache-2.0 | [Files](notices/group-0.14.0/) |
| [guillotiere 0.7.0](https://crates.io/crates/guillotiere/0.7.0) | MIT/Apache-2.0 | [Files](notices/guillotiere-0.7.0/) |
| [harfrust 0.16.2](https://crates.io/crates/harfrust/0.16.2) | MIT | [Files](notices/harfrust-0.16.2/) |
| [hashbrown 0.17.2](https://crates.io/crates/hashbrown/0.17.2) | MIT OR Apache-2.0 | [Files](notices/hashbrown-0.17.2/) |
| [heck 0.5.0](https://crates.io/crates/heck/0.5.0) | MIT OR Apache-2.0 | [Files](notices/heck-0.5.0/) |
| [hkdf 0.13.0](https://crates.io/crates/hkdf/0.13.0) | MIT OR Apache-2.0 | [Files](notices/hkdf-0.13.0/) |
| [hmac 0.13.0](https://crates.io/crates/hmac/0.13.0) | MIT OR Apache-2.0 | [Files](notices/hmac-0.13.0/) |
| [html-escape 0.2.15](https://crates.io/crates/html-escape/0.2.15) | MIT | [Files](notices/html-escape-0.2.15/) |
| [html5ever 0.40.1](https://crates.io/crates/html5ever/0.40.1) | MIT OR Apache-2.0 | [Files](notices/html5ever-0.40.1/) |
| [http 1.6.0](https://crates.io/crates/http/1.6.0) | MIT OR Apache-2.0 | [Files](notices/http-1.6.0/) |
| [httparse 1.10.1](https://crates.io/crates/httparse/1.10.1) | MIT OR Apache-2.0 | [Files](notices/httparse-1.10.1/) |
| [hybrid-array 0.4.16](https://crates.io/crates/hybrid-array/0.4.16) | MIT OR Apache-2.0 | [Files](notices/hybrid-array-0.4.16/) |
| [icu_casemap 2.4.0](https://crates.io/crates/icu_casemap/2.4.0) | Unicode-3.0 | [Files](notices/icu_casemap-2.4.0/) |
| [icu_casemap_data 2.4.0](https://crates.io/crates/icu_casemap_data/2.4.0) | Unicode-3.0 | [Files](notices/icu_casemap_data-2.4.0/) |
| [icu_collections 2.4.0](https://crates.io/crates/icu_collections/2.4.0) | Unicode-3.0 | [Files](notices/icu_collections-2.4.0/) |
| [icu_locale_core 2.4.0](https://crates.io/crates/icu_locale_core/2.4.0) | Unicode-3.0 | [Files](notices/icu_locale_core-2.4.0/) |
| [icu_locale_fallback 2.4.0](https://crates.io/crates/icu_locale_fallback/2.4.0) | Unicode-3.0 | [Files](notices/icu_locale_fallback-2.4.0/) |
| [icu_locale_fallback_data 2.4.0](https://crates.io/crates/icu_locale_fallback_data/2.4.0) | Unicode-3.0 | [Files](notices/icu_locale_fallback_data-2.4.0/) |
| [icu_normalizer 2.4.0](https://crates.io/crates/icu_normalizer/2.4.0) | Unicode-3.0 | [Files](notices/icu_normalizer-2.4.0/) |
| [icu_normalizer_data 2.4.0](https://crates.io/crates/icu_normalizer_data/2.4.0) | Unicode-3.0 | [Files](notices/icu_normalizer_data-2.4.0/) |
| [icu_properties 2.4.0](https://crates.io/crates/icu_properties/2.4.0) | Unicode-3.0 | [Files](notices/icu_properties-2.4.0/) |
| [icu_properties_data 2.4.0](https://crates.io/crates/icu_properties_data/2.4.0) | Unicode-3.0 | [Files](notices/icu_properties_data-2.4.0/) |
| [icu_provider 2.4.0](https://crates.io/crates/icu_provider/2.4.0) | Unicode-3.0 | [Files](notices/icu_provider-2.4.0/) |
| [icu_segmenter 2.4.0](https://crates.io/crates/icu_segmenter/2.4.0) | Unicode-3.0 | [Files](notices/icu_segmenter-2.4.0/) |
| [icu_segmenter_data 2.4.0](https://crates.io/crates/icu_segmenter_data/2.4.0) | Unicode-3.0 | [Files](notices/icu_segmenter_data-2.4.0/) |
| [ident_case 1.0.1](https://crates.io/crates/ident_case/1.0.1) | MIT/Apache-2.0 | [Files](notices/ident_case-1.0.1/) |
| [idna 1.1.0](https://crates.io/crates/idna/1.1.0) | MIT OR Apache-2.0 | [Files](notices/idna-1.1.0/) |
| [idna_adapter 1.2.2](https://crates.io/crates/idna_adapter/1.2.2) | Apache-2.0 OR MIT | [Files](notices/idna_adapter-1.2.2/) |
| [image 0.25.10](https://crates.io/crates/image/0.25.10) | MIT OR Apache-2.0 | [Files](notices/image-0.25.10/) |
| [image-webp 0.2.5](https://crates.io/crates/image-webp/0.2.5) | MIT OR Apache-2.0 | [Files](notices/image-webp-0.2.5/) |
| [image_filters_types 0.1.0](https://crates.io/crates/image_filters_types/0.1.0) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [imagesize 0.15.0](https://crates.io/crates/imagesize/0.15.0) | MIT | [Files](notices/imagesize-0.15.0/) |
| [indexmap 2.15.0](https://crates.io/crates/indexmap/2.15.0) | Apache-2.0 OR MIT | [Files](notices/indexmap-2.15.0/) |
| [inout 0.2.6](https://crates.io/crates/inout/0.2.6) | MIT OR Apache-2.0 | [Files](notices/inout-0.2.6/) |
| [itertools 0.14.0](https://crates.io/crates/itertools/0.14.0) | MIT OR Apache-2.0 | [Files](notices/itertools-0.14.0/) |
| [itoa 1.0.19](https://crates.io/crates/itoa/1.0.19) | MIT OR Apache-2.0 | [Files](notices/itoa-1.0.19/) |
| [keyboard-types 0.8.3](https://crates.io/crates/keyboard-types/0.8.3) | MIT OR Apache-2.0 | [Files](notices/keyboard-types-0.8.3/) |
| [khronos_api 3.1.0](https://crates.io/crates/khronos_api/3.1.0) | Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [kurbo 0.13.2](https://crates.io/crates/kurbo/0.13.2) | Apache-2.0 OR MIT | [Files](notices/kurbo-0.13.2/) |
| [libc 0.2.192](https://crates.io/crates/libc/0.2.192) | MIT OR Apache-2.0 | [Files](notices/libc-0.2.192/) |
| [libloading 0.8.9](https://crates.io/crates/libloading/0.8.9) | ISC | [Files](notices/libloading-0.8.9/) |
| [libm 0.2.16](https://crates.io/crates/libm/0.2.16) | MIT | [Files](notices/libm-0.2.16/) |
| [linebender_resource_handle 0.1.1](https://crates.io/crates/linebender_resource_handle/0.1.1) | Apache-2.0 OR MIT | [Files](notices/linebender_resource_handle-0.1.1/) |
| [linux-raw-sys 0.12.1](https://crates.io/crates/linux-raw-sys/0.12.1) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Files](notices/linux-raw-sys-0.12.1/) |
| [linux-raw-sys 0.4.15](https://crates.io/crates/linux-raw-sys/0.4.15) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Files](notices/linux-raw-sys-0.4.15/) |
| [litemap 0.8.3](https://crates.io/crates/litemap/0.8.3) | Unicode-3.0 | [Files](notices/litemap-0.8.3/) |
| [litrs 1.1.0](https://crates.io/crates/litrs/1.1.0) | MIT OR Apache-2.0 | [Files](notices/litrs-1.1.0/) |
| [lock_api 0.4.14](https://crates.io/crates/lock_api/0.4.14) | MIT OR Apache-2.0 | [Files](notices/lock_api-0.4.14/) |
| [log 0.4.35](https://crates.io/crates/log/0.4.35) | MIT OR Apache-2.0 | [Files](notices/log-0.4.35/) |
| [malloc_size_of_derive 0.1.3](https://crates.io/crates/malloc_size_of_derive/0.1.3) | MIT OR Apache-2.0 | [Files](notices/malloc_size_of_derive-0.1.3/) |
| [markup5ever 0.40.0](https://crates.io/crates/markup5ever/0.40.0) | MIT OR Apache-2.0 | [Files](notices/markup5ever-0.40.0/) |
| [memchr 2.8.4](https://crates.io/crates/memchr/2.8.4) | Unlicense OR MIT | [Files](notices/memchr-2.8.4/) |
| [memmap2 0.9.12](https://crates.io/crates/memmap2/0.9.12) | MIT OR Apache-2.0 | [Files](notices/memmap2-0.9.12/) |
| [memoffset 0.9.1](https://crates.io/crates/memoffset/0.9.1) | MIT | [Files](notices/memoffset-0.9.1/) |
| [mime 0.3.18](https://crates.io/crates/mime/0.3.18) | MIT OR Apache-2.0 | [Files](notices/mime-0.3.18/) |
| [miniz_oxide 0.8.9](https://crates.io/crates/miniz_oxide/0.8.9) | MIT OR Zlib OR Apache-2.0 | [Files](notices/miniz_oxide-0.8.9/) |
| [miniz_oxide 0.9.1](https://crates.io/crates/miniz_oxide/0.9.1) | MIT OR Zlib OR Apache-2.0 | [Files](notices/miniz_oxide-0.9.1/) |
| [moxcms 0.8.2](https://crates.io/crates/moxcms/0.8.2) | BSD-3-Clause OR Apache-2.0 | [Files](notices/moxcms-0.8.2/) |
| [multiversion_no_op 1.0.0](https://crates.io/crates/multiversion_no_op/1.0.0) | Apache-2.0 OR MIT | [Files](notices/multiversion_no_op-1.0.0/) |
| [new_debug_unreachable 1.0.6](https://crates.io/crates/new_debug_unreachable/1.0.6) | MIT | [Files](notices/new_debug_unreachable-1.0.6/) |
| [nohash-hasher 0.2.0](https://crates.io/crates/nohash-hasher/0.2.0) | Apache-2.0 OR MIT | [Files](notices/nohash-hasher-0.2.0/) |
| [num-derive 0.4.2](https://crates.io/crates/num-derive/0.4.2) | MIT OR Apache-2.0 | [Files](notices/num-derive-0.4.2/) |
| [num-integer 0.1.47](https://crates.io/crates/num-integer/0.1.47) | MIT OR Apache-2.0 | [Files](notices/num-integer-0.1.47/) |
| [num-traits 0.2.19](https://crates.io/crates/num-traits/0.2.19) | MIT OR Apache-2.0 | [Files](notices/num-traits-0.2.19/) |
| [num_cpus 1.17.0](https://crates.io/crates/num_cpus/1.17.0) | MIT OR Apache-2.0 | [Files](notices/num_cpus-1.17.0/) |
| [once_cell 1.21.4](https://crates.io/crates/once_cell/1.21.4) | MIT OR Apache-2.0 | [Files](notices/once_cell-1.21.4/) |
| [owned_ttf_parser 0.25.3](https://crates.io/crates/owned_ttf_parser/0.25.3) | Apache-2.0 | [Files](notices/owned_ttf_parser-0.25.3/) |
| [p256 0.14.0](https://crates.io/crates/p256/0.14.0) | Apache-2.0 OR MIT | [Files](notices/p256-0.14.0/) |
| [p384 0.14.0](https://crates.io/crates/p384/0.14.0) | Apache-2.0 OR MIT | [Files](notices/p384-0.14.0/) |
| [parking_lot 0.12.5](https://crates.io/crates/parking_lot/0.12.5) | MIT OR Apache-2.0 | [Files](notices/parking_lot-0.12.5/) |
| [parking_lot_core 0.9.12](https://crates.io/crates/parking_lot_core/0.9.12) | MIT OR Apache-2.0 | [Files](notices/parking_lot_core-0.9.12/) |
| [parlance 0.1.2](https://crates.io/crates/parlance/0.1.2) | Apache-2.0 OR MIT | [Files](notices/parlance-0.1.2/) |
| [parley 0.14.0](https://crates.io/crates/parley/0.14.0) | Apache-2.0 OR MIT | [Files](notices/parley-0.14.0/) |
| [parley_data 0.14.0](https://crates.io/crates/parley_data/0.14.0) | Apache-2.0 OR MIT | [Files](notices/parley_data-0.14.0/) |
| [parley_emoji 0.14.0](https://crates.io/crates/parley_emoji/0.14.0) | MIT | [Files](notices/parley_emoji-0.14.0/) |
| [parley_engine 0.14.0](https://crates.io/crates/parley_engine/0.14.0) | Apache-2.0 OR MIT | [Files](notices/parley_engine-0.14.0/) |
| [parley_web 0.2.0](https://crates.io/crates/parley_web/0.2.0) | MIT OR Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [paste 1.0.15](https://crates.io/crates/paste/1.0.15) | MIT OR Apache-2.0 | [Files](notices/paste-1.0.15/) |
| [pem-rfc7468 1.0.0](https://crates.io/crates/pem-rfc7468/1.0.0) | Apache-2.0 OR MIT | [Files](notices/pem-rfc7468-1.0.0/) |
| [peniko 0.6.1](https://crates.io/crates/peniko/0.6.1) | Apache-2.0 OR MIT | [Files](notices/peniko-0.6.1/) |
| [percent-encoding 2.3.2](https://crates.io/crates/percent-encoding/2.3.2) | MIT OR Apache-2.0 | [Files](notices/percent-encoding-2.3.2/) |
| [phf 0.14.0](https://crates.io/crates/phf/0.14.0) | MIT | [Files](notices/phf-0.14.0/) |
| [phf_codegen 0.14.0](https://crates.io/crates/phf_codegen/0.14.0) | MIT | [Files](notices/phf_codegen-0.14.0/) |
| [phf_generator 0.14.0](https://crates.io/crates/phf_generator/0.14.0) | MIT | [Files](notices/phf_generator-0.14.0/) |
| [phf_macros 0.14.0](https://crates.io/crates/phf_macros/0.14.0) | MIT | [Files](notices/phf_macros-0.14.0/) |
| [phf_shared 0.14.0](https://crates.io/crates/phf_shared/0.14.0) | MIT | [Files](notices/phf_shared-0.14.0/) |
| [pico-args 0.5.0](https://crates.io/crates/pico-args/0.5.0) | MIT | [Files](notices/pico-args-0.5.0/) |
| [pin-project-lite 0.2.19](https://crates.io/crates/pin-project-lite/0.2.19) | Apache-2.0 OR MIT | [Files](notices/pin-project-lite-0.2.19/) |
| [pkcs1 0.8.0](https://crates.io/crates/pkcs1/0.8.0) | Apache-2.0 OR MIT | [Files](notices/pkcs1-0.8.0/) |
| [pkcs8 0.11.0](https://crates.io/crates/pkcs8/0.11.0) | Apache-2.0 OR MIT | [Files](notices/pkcs8-0.11.0/) |
| [pkg-config 0.3.34](https://crates.io/crates/pkg-config/0.3.34) | MIT OR Apache-2.0 | [Files](notices/pkg-config-0.3.34/) |
| [png 0.18.1](https://crates.io/crates/png/0.18.1) | MIT OR Apache-2.0 | [Files](notices/png-0.18.1/) |
| [polling 3.12.0](https://crates.io/crates/polling/3.12.0) | Apache-2.0 OR MIT | [Files](notices/polling-3.12.0/) |
| [poly1305 0.9.1](https://crates.io/crates/poly1305/0.9.1) | Apache-2.0 OR MIT | [Files](notices/poly1305-0.9.1/) |
| [polycool 0.4.0](https://crates.io/crates/polycool/0.4.0) | MIT OR Apache-2.0 | [Files](notices/polycool-0.4.0/) |
| [polyval 0.7.3](https://crates.io/crates/polyval/0.7.3) | Apache-2.0 OR MIT | [Files](notices/polyval-0.7.3/) |
| [potential_utf 0.1.6](https://crates.io/crates/potential_utf/0.1.6) | Unicode-3.0 | [Files](notices/potential_utf-0.1.6/) |
| [precomputed-hash 0.1.1](https://crates.io/crates/precomputed-hash/0.1.1) | MIT | [Files](notices/precomputed-hash-0.1.1/) |
| [primefield 0.14.0](https://crates.io/crates/primefield/0.14.0) | Apache-2.0 OR MIT | [Files](notices/primefield-0.14.0/) |
| [primeorder 0.14.0](https://crates.io/crates/primeorder/0.14.0) | Apache-2.0 OR MIT | [Files](notices/primeorder-0.14.0/) |
| [proc-macro2 1.0.109](https://crates.io/crates/proc-macro2/1.0.109) | MIT OR Apache-2.0 | [Files](notices/proc-macro2-1.0.109/) |
| [profiling 1.0.18](https://crates.io/crates/profiling/1.0.18) | MIT OR Apache-2.0 | [Files](notices/profiling-1.0.18/) |
| [pxfm 0.2.4](https://crates.io/crates/pxfm/0.2.4) | BSD-3-Clause OR Apache-2.0 | [Files](notices/pxfm-0.2.4/) |
| [quick-error 2.0.1](https://crates.io/crates/quick-error/2.0.1) | MIT/Apache-2.0 | [Files](notices/quick-error-2.0.1/) |
| [quick-xml 0.41.0](https://crates.io/crates/quick-xml/0.41.0) | MIT | [Files](notices/quick-xml-0.41.0/) |
| [quote 1.0.47](https://crates.io/crates/quote/1.0.47) | MIT OR Apache-2.0 | [Files](notices/quote-1.0.47/) |
| [rand 0.8.8](https://crates.io/crates/rand/0.8.8) | MIT OR Apache-2.0 | [Files](notices/rand-0.8.8/) |
| [rand_core 0.10.1](https://crates.io/crates/rand_core/0.10.1) | MIT OR Apache-2.0 | [Files](notices/rand_core-0.10.1/) |
| [rand_core 0.6.4](https://crates.io/crates/rand_core/0.6.4) | MIT OR Apache-2.0 | [Files](notices/rand_core-0.6.4/) |
| [raw-window-handle 0.6.2](https://crates.io/crates/raw-window-handle/0.6.2) | MIT OR Apache-2.0 OR Zlib | [Files](notices/raw-window-handle-0.6.2/) |
| [rayon 1.12.0](https://crates.io/crates/rayon/1.12.0) | MIT OR Apache-2.0 | [Files](notices/rayon-1.12.0/) |
| [rayon-core 1.13.0](https://crates.io/crates/rayon-core/1.13.0) | MIT OR Apache-2.0 | [Files](notices/rayon-core-1.13.0/) |
| [read-fonts 0.47.0](https://crates.io/crates/read-fonts/0.47.0) | MIT OR Apache-2.0 | [Files](notices/read-fonts-0.47.0/) |
| [rfc6979 0.6.0](https://crates.io/crates/rfc6979/0.6.0) | Apache-2.0 OR MIT | [Files](notices/rfc6979-0.6.0/) |
| [roxmltree 0.21.3](https://crates.io/crates/roxmltree/0.21.3) | MIT OR Apache-2.0 | [Files](notices/roxmltree-0.21.3/) |
| [rsa 0.10.0](https://crates.io/crates/rsa/0.10.0) | MIT OR Apache-2.0 | [Files](notices/rsa-0.10.0/) |
| [rustc-hash 2.1.5](https://crates.io/crates/rustc-hash/2.1.5) | Apache-2.0 OR MIT | [Files](notices/rustc-hash-2.1.5/) |
| [rustc_version 0.4.1](https://crates.io/crates/rustc_version/0.4.1) | MIT OR Apache-2.0 | [Files](notices/rustc_version-0.4.1/) |
| [rustix 0.38.44](https://crates.io/crates/rustix/0.38.44) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Files](notices/rustix-0.38.44/) |
| [rustix 1.1.7](https://crates.io/crates/rustix/1.1.7) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Files](notices/rustix-1.1.7/) |
| [rustls 0.23.49](https://crates.io/crates/rustls/0.23.49) | Apache-2.0 OR ISC OR MIT | [Files](notices/rustls-0.23.49/) |
| [rustls-pki-types 1.16.0](https://crates.io/crates/rustls-pki-types/1.16.0) | MIT OR Apache-2.0 | [Files](notices/rustls-pki-types-1.16.0/) |
| [rustls-rustcrypto 0.1.0-pre.0](https://crates.io/crates/rustls-rustcrypto/0.1.0-pre.0) | MIT OR Apache-2.0 | [Files](notices/rustls-rustcrypto-0.1.0-pre.0/) |
| [rustls-webpki 0.103.17](https://crates.io/crates/rustls-webpki/0.103.17) | ISC | [Files](notices/rustls-webpki-0.103.17/) |
| [rustversion 1.0.23](https://crates.io/crates/rustversion/1.0.23) | MIT OR Apache-2.0 | [Files](notices/rustversion-1.0.23/) |
| [same-file 1.0.6](https://crates.io/crates/same-file/1.0.6) | Unlicense/MIT | [Files](notices/same-file-1.0.6/) |
| [scoped-tls 1.0.1](https://crates.io/crates/scoped-tls/1.0.1) | MIT/Apache-2.0 | [Files](notices/scoped-tls-1.0.1/) |
| [scopeguard 1.2.0](https://crates.io/crates/scopeguard/1.2.0) | MIT OR Apache-2.0 | [Files](notices/scopeguard-1.2.0/) |
| [sec1 0.8.1](https://crates.io/crates/sec1/0.8.1) | Apache-2.0 OR MIT | [Files](notices/sec1-0.8.1/) |
| [selectors 0.44.0](https://crates.io/crates/selectors/0.44.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [semver 1.0.28](https://crates.io/crates/semver/1.0.28) | MIT OR Apache-2.0 | [Files](notices/semver-1.0.28/) |
| [serde 1.0.230](https://crates.io/crates/serde/1.0.230) | MIT OR Apache-2.0 | [Files](notices/serde-1.0.230/) |
| [serde_core 1.0.230](https://crates.io/crates/serde_core/1.0.230) | MIT OR Apache-2.0 | [Files](notices/serde_core-1.0.230/) |
| [serde_derive 1.0.230](https://crates.io/crates/serde_derive/1.0.230) | MIT OR Apache-2.0 | [Files](notices/serde_derive-1.0.230/) |
| [serde_json 1.0.157](https://crates.io/crates/serde_json/1.0.157) | MIT OR Apache-2.0 | [Files](notices/serde_json-1.0.157/) |
| [serde_spanned 1.1.3](https://crates.io/crates/serde_spanned/1.1.3) | MIT OR Apache-2.0 | [Files](notices/serde_spanned-1.1.3/) |
| [servo_arc 0.7.0](https://crates.io/crates/servo_arc/0.7.0) | MIT OR Apache-2.0 | [Files](notices/servo_arc-0.7.0/) |
| [sha2 0.11.3](https://crates.io/crates/sha2/0.11.3) | MIT OR Apache-2.0 | [Files](notices/sha2-0.11.3/) |
| [shlex 2.0.1](https://crates.io/crates/shlex/2.0.1) | MIT OR Apache-2.0 | [Files](notices/shlex-2.0.1/) |
| [signature 3.0.0](https://crates.io/crates/signature/3.0.0) | Apache-2.0 OR MIT | [Files](notices/signature-3.0.0/) |
| [simd-adler32 0.3.10](https://crates.io/crates/simd-adler32/0.3.10) | MIT | [Files](notices/simd-adler32-0.3.10/) |
| [simdutf8 0.1.5](https://crates.io/crates/simdutf8/0.1.5) | MIT OR Apache-2.0 | [Files](notices/simdutf8-0.1.5/) |
| [simplecss 0.2.2](https://crates.io/crates/simplecss/0.2.2) | Apache-2.0 OR MIT | [Files](notices/simplecss-0.2.2/) |
| [siphasher 1.0.6](https://crates.io/crates/siphasher/1.0.6) | MIT OR Apache-2.0 | [Files](notices/siphasher-1.0.6/) |
| [skrifa 0.50.0](https://crates.io/crates/skrifa/0.50.0) | MIT OR Apache-2.0 | [Files](notices/skrifa-0.50.0/) |
| [slab 0.4.12](https://crates.io/crates/slab/0.4.12) | MIT | [Files](notices/slab-0.4.12/) |
| [slotmap 1.1.1](https://crates.io/crates/slotmap/1.1.1) | Zlib | [Files](notices/slotmap-1.1.1/) |
| [smallbitvec 2.6.1](https://crates.io/crates/smallbitvec/2.6.1) | MIT OR Apache-2.0 | [Files](notices/smallbitvec-2.6.1/) |
| [smallvec 1.16.7](https://crates.io/crates/smallvec/1.16.7) | MIT OR Apache-2.0 | [Files](notices/smallvec-1.16.7/) |
| [smithay-client-toolkit 0.20.0](https://crates.io/crates/smithay-client-toolkit/0.20.0) | MIT | [Files](notices/smithay-client-toolkit-0.20.0/) |
| [smithay-clipboard 0.7.3](https://crates.io/crates/smithay-clipboard/0.7.3) | MIT | [Files](notices/smithay-clipboard-0.7.3/) |
| [smol_str 0.2.2](https://crates.io/crates/smol_str/0.2.2) | MIT OR Apache-2.0 | [Files](notices/smol_str-0.2.2/) |
| [smol_str 0.3.7](https://crates.io/crates/smol_str/0.3.7) | MIT OR Apache-2.0 | [Files](notices/smol_str-0.3.7/) |
| [spki 0.8.1](https://crates.io/crates/spki/0.8.1) | Apache-2.0 OR MIT | [Files](notices/spki-0.8.1/) |
| [stable_deref_trait 1.2.1](https://crates.io/crates/stable_deref_trait/1.2.1) | MIT OR Apache-2.0 | [Files](notices/stable_deref_trait-1.2.1/) |
| [static_assertions 1.1.0](https://crates.io/crates/static_assertions/1.1.0) | MIT OR Apache-2.0 | [Files](notices/static_assertions-1.1.0/) |
| [strict-num 0.1.1](https://crates.io/crates/strict-num/0.1.1) | MIT | [Files](notices/strict-num-0.1.1/) |
| [string_cache 0.11.0](https://crates.io/crates/string_cache/0.11.0) | MIT OR Apache-2.0 | [Files](notices/string_cache-0.11.0/) |
| [string_cache_codegen 0.11.2](https://crates.io/crates/string_cache_codegen/0.11.2) | MIT OR Apache-2.0 | [Files](notices/string_cache_codegen-0.11.2/) |
| [strum 0.28.0](https://crates.io/crates/strum/0.28.0) | MIT | [Files](notices/strum-0.28.0/) |
| [strum_macros 0.28.0](https://crates.io/crates/strum_macros/0.28.0) | MIT | [Files](notices/strum_macros-0.28.0/) |
| [stylo 0.26.0](https://crates.io/crates/stylo/0.26.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [stylo_atoms 0.26.0](https://crates.io/crates/stylo_atoms/0.26.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [stylo_derive 0.26.0](https://crates.io/crates/stylo_derive/0.26.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [stylo_dom 0.26.0](https://crates.io/crates/stylo_dom/0.26.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [stylo_malloc_size_of 0.26.0](https://crates.io/crates/stylo_malloc_size_of/0.26.0) | MIT OR Apache-2.0 | [Files](notices/stylo_malloc_size_of-0.26.0/) |
| [stylo_static_prefs 0.26.0](https://crates.io/crates/stylo_static_prefs/0.26.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [stylo_taffy 0.3.0-beta.8](https://crates.io/crates/stylo_taffy/0.3.0-beta.8) | MIT OR Apache-2.0 OR MPL-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [stylo_traits 0.26.0](https://crates.io/crates/stylo_traits/0.26.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [subtle 2.6.1](https://crates.io/crates/subtle/2.6.1) | BSD-3-Clause | [Files](notices/subtle-2.6.1/) |
| [svgtypes 0.16.2](https://crates.io/crates/svgtypes/0.16.2) | Apache-2.0 OR MIT | [Files](notices/svgtypes-0.16.2/) |
| [syn 2.0.119](https://crates.io/crates/syn/2.0.119) | MIT OR Apache-2.0 | [Files](notices/syn-2.0.119/) |
| [syn 3.0.10](https://crates.io/crates/syn/3.0.10) | MIT OR Apache-2.0 | [Files](notices/syn-3.0.10/) |
| [synstructure 0.13.2](https://crates.io/crates/synstructure/0.13.2) | MIT | [Files](notices/synstructure-0.13.2/) |
| [synstructure 0.14.0](https://crates.io/crates/synstructure/0.14.0) | MIT | [Files](notices/synstructure-0.14.0/) |
| [taffy 0.17.0](https://crates.io/crates/taffy/0.17.0) | MIT | [Text](notices/standard/Taffy-MIT.txt) |
| [tendril 0.5.1](https://crates.io/crates/tendril/0.5.1) | MIT OR Apache-2.0 | [Files](notices/tendril-0.5.1/) |
| [thin-vec 0.2.21](https://crates.io/crates/thin-vec/0.2.21) | MIT OR Apache-2.0 | [Files](notices/thin-vec-0.2.21/) |
| [thiserror 1.0.69](https://crates.io/crates/thiserror/1.0.69) | MIT OR Apache-2.0 | [Files](notices/thiserror-1.0.69/) |
| [thiserror 2.0.24](https://crates.io/crates/thiserror/2.0.24) | MIT OR Apache-2.0 | [Files](notices/thiserror-2.0.24/) |
| [thiserror-impl 1.0.69](https://crates.io/crates/thiserror-impl/1.0.69) | MIT OR Apache-2.0 | [Files](notices/thiserror-impl-1.0.69/) |
| [thiserror-impl 2.0.24](https://crates.io/crates/thiserror-impl/2.0.24) | MIT OR Apache-2.0 | [Files](notices/thiserror-impl-2.0.24/) |
| [tiny-skia-path 0.12.0](https://crates.io/crates/tiny-skia-path/0.12.0) | BSD-3-Clause | [Files](notices/tiny-skia-path-0.12.0/) |
| [tinystr 0.8.5](https://crates.io/crates/tinystr/0.8.5) | Unicode-3.0 | [Files](notices/tinystr-0.8.5/) |
| [to_shmem 0.9.0](https://crates.io/crates/to_shmem/0.9.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [to_shmem_derive 0.3.0](https://crates.io/crates/to_shmem_derive/0.3.0) | MPL-2.0 | [Text](notices/standard/MPL-2.0.txt) |
| [toml 1.2.3+spec-1.1.0](https://crates.io/crates/toml/1.2.3+spec-1.1.0) | MIT OR Apache-2.0 | [Files](notices/toml-1.2.3+spec-1.1.0/) |
| [toml_datetime 1.1.3+spec-1.1.0](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | MIT OR Apache-2.0 | [Files](notices/toml_datetime-1.1.3+spec-1.1.0/) |
| [toml_parser 1.1.7+spec-1.1.0](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) | MIT OR Apache-2.0 | [Files](notices/toml_parser-1.1.7+spec-1.1.0/) |
| [toml_writer 1.2.0+spec-1.1.0](https://crates.io/crates/toml_writer/1.2.0+spec-1.1.0) | MIT OR Apache-2.0 | [Files](notices/toml_writer-1.2.0+spec-1.1.0/) |
| [tracing 0.1.45](https://crates.io/crates/tracing/0.1.45) | MIT | [Files](notices/tracing-0.1.45/) |
| [tracing-core 0.1.37](https://crates.io/crates/tracing-core/0.1.37) | MIT | [Files](notices/tracing-core-0.1.37/) |
| [ttf-parser 0.25.1](https://crates.io/crates/ttf-parser/0.25.1) | MIT OR Apache-2.0 | [Files](notices/ttf-parser-0.25.1/) |
| [typenum 1.20.1](https://crates.io/crates/typenum/1.20.1) | MIT OR Apache-2.0 | [Files](notices/typenum-1.20.1/) |
| [uluru 3.1.0](https://crates.io/crates/uluru/3.1.0) | MPL-2.0 | [Files](notices/uluru-3.1.0/) |
| [unicode-bidi 0.3.18](https://crates.io/crates/unicode-bidi/0.3.18) | MIT OR Apache-2.0 | [Files](notices/unicode-bidi-0.3.18/) |
| [unicode-ident 1.0.27](https://crates.io/crates/unicode-ident/1.0.27) | (MIT OR Apache-2.0) AND Unicode-3.0 | [Files](notices/unicode-ident-1.0.27/) |
| [unicode-script 0.5.9](https://crates.io/crates/unicode-script/0.5.9) | MIT OR Apache-2.0 | [Files](notices/unicode-script-0.5.9/) |
| [unicode-segmentation 1.14.0](https://crates.io/crates/unicode-segmentation/1.14.0) | MIT OR Apache-2.0 | [Files](notices/unicode-segmentation-1.14.0/) |
| [unicode-vo 0.1.0](https://crates.io/crates/unicode-vo/0.1.0) | MIT/Apache-2.0 | [Files](notices/unicode-vo-0.1.0/) |
| [universal-hash 0.6.1](https://crates.io/crates/universal-hash/0.6.1) | MIT OR Apache-2.0 | [Files](notices/universal-hash-0.6.1/) |
| [untrusted 0.9.0](https://crates.io/crates/untrusted/0.9.0) | ISC | [Files](notices/untrusted-0.9.0/) |
| [ureq 3.6.0](https://crates.io/crates/ureq/3.6.0) | MIT OR Apache-2.0 | [Files](notices/ureq-3.6.0/) |
| [ureq-proto 0.7.2](https://crates.io/crates/ureq-proto/0.7.2) | MIT OR Apache-2.0 | [Files](notices/ureq-proto-0.7.2/) |
| [url 2.5.9](https://crates.io/crates/url/2.5.9) | MIT OR Apache-2.0 | [Files](notices/url-2.5.9/) |
| [usvg 0.51.0](https://crates.io/crates/usvg/0.51.0) | Apache-2.0 OR MIT | [Files](notices/usvg-0.51.0/) |
| [utf8-zero 0.8.1](https://crates.io/crates/utf8-zero/0.8.1) | MIT OR Apache-2.0 | [Files](notices/utf8-zero-0.8.1/) |
| [utf8_iter 1.1.0](https://crates.io/crates/utf8_iter/1.1.0) | Apache-2.0 OR MIT | [Files](notices/utf8_iter-1.1.0/) |
| [utf_types 1.0.0](https://crates.io/crates/utf_types/1.0.0) | Apache-2.0 OR MIT | [Files](notices/utf_types-1.0.0/) |
| [vello_common 0.5.0](https://crates.io/crates/vello_common/0.5.0) | Apache-2.0 OR MIT | [Files](notices/vello_common-0.5.0/) |
| [vello_cpu 0.5.0](https://crates.io/crates/vello_cpu/0.5.0) | Apache-2.0 OR MIT | [Files](notices/vello_cpu-0.5.0/) |
| [version_check 0.9.5](https://crates.io/crates/version_check/0.9.5) | MIT/Apache-2.0 | [Files](notices/version_check-0.9.5/) |
| [void 1.0.2](https://crates.io/crates/void/1.0.2) | MIT | [Files](notices/void-1.0.2/) |
| [walkdir 2.5.1](https://crates.io/crates/walkdir/2.5.1) | Unlicense/MIT | [Files](notices/walkdir-2.5.1/) |
| [wayland-backend 0.3.17](https://crates.io/crates/wayland-backend/0.3.17) | MIT | [Files](notices/wayland-backend-0.3.17/) |
| [wayland-client 0.31.15](https://crates.io/crates/wayland-client/0.31.15) | MIT | [Files](notices/wayland-client-0.31.15/) |
| [wayland-csd-frame 0.3.0](https://crates.io/crates/wayland-csd-frame/0.3.0) | MIT | [Files](notices/wayland-csd-frame-0.3.0/) |
| [wayland-cursor 0.31.14](https://crates.io/crates/wayland-cursor/0.31.14) | MIT | [Files](notices/wayland-cursor-0.31.14/) |
| [wayland-protocols 0.32.13](https://crates.io/crates/wayland-protocols/0.32.13) | MIT | [Files](notices/wayland-protocols-0.32.13/) |
| [wayland-protocols-experimental 20250721.0.1](https://crates.io/crates/wayland-protocols-experimental/20250721.0.1) | MIT | [Files](notices/wayland-protocols-experimental-20250721.0.1/) |
| [wayland-protocols-misc 0.3.12](https://crates.io/crates/wayland-protocols-misc/0.3.12) | MIT | [Files](notices/wayland-protocols-misc-0.3.12/) |
| [wayland-protocols-wlr 0.3.12](https://crates.io/crates/wayland-protocols-wlr/0.3.12) | MIT | [Files](notices/wayland-protocols-wlr-0.3.12/) |
| [wayland-scanner 0.31.11](https://crates.io/crates/wayland-scanner/0.31.11) | MIT | [Files](notices/wayland-scanner-0.31.11/) |
| [wayland-sys 0.31.11](https://crates.io/crates/wayland-sys/0.31.11) | MIT | [Files](notices/wayland-sys-0.31.11/) |
| [web-time 1.1.0](https://crates.io/crates/web-time/1.1.0) | MIT OR Apache-2.0 | [Files](notices/web-time-1.1.0/) |
| [web_atoms 0.3.0](https://crates.io/crates/web_atoms/0.3.0) | MIT OR Apache-2.0 | [Files](notices/web_atoms-0.3.0/) |
| [webbrowser 1.2.9](https://crates.io/crates/webbrowser/1.2.9) | MIT OR Apache-2.0 | [Files](notices/webbrowser-1.2.9/) |
| [webpki-roots 1.0.12](https://crates.io/crates/webpki-roots/1.0.12) | CDLA-Permissive-2.0 | [Files](notices/webpki-roots-1.0.12/) |
| [weezl 0.1.12](https://crates.io/crates/weezl/0.1.12) | MIT OR Apache-2.0 | [Files](notices/weezl-0.1.12/) |
| [winapi 0.3.9](https://crates.io/crates/winapi/0.3.9) | MIT/Apache-2.0 | [Files](notices/winapi-0.3.9/) |
| [winapi-x86_64-pc-windows-gnu 0.4.0](https://crates.io/crates/winapi-x86_64-pc-windows-gnu/0.4.0) | MIT/Apache-2.0 | [Text](notices/standard/Apache-2.0.txt) |
| [windows 0.62.2](https://crates.io/crates/windows/0.62.2) | MIT OR Apache-2.0 | [Files](notices/windows-0.62.2/) |
| [windows-collections 0.3.2](https://crates.io/crates/windows-collections/0.3.2) | MIT OR Apache-2.0 | [Files](notices/windows-collections-0.3.2/) |
| [windows-core 0.62.2](https://crates.io/crates/windows-core/0.62.2) | MIT OR Apache-2.0 | [Files](notices/windows-core-0.62.2/) |
| [windows-future 0.3.2](https://crates.io/crates/windows-future/0.3.2) | MIT OR Apache-2.0 | [Files](notices/windows-future-0.3.2/) |
| [windows-implement 0.60.2](https://crates.io/crates/windows-implement/0.60.2) | MIT OR Apache-2.0 | [Files](notices/windows-implement-0.60.2/) |
| [windows-interface 0.59.3](https://crates.io/crates/windows-interface/0.59.3) | MIT OR Apache-2.0 | [Files](notices/windows-interface-0.59.3/) |
| [windows-link 0.2.1](https://crates.io/crates/windows-link/0.2.1) | MIT OR Apache-2.0 | [Files](notices/windows-link-0.2.1/) |
| [windows-numerics 0.3.1](https://crates.io/crates/windows-numerics/0.3.1) | MIT OR Apache-2.0 | [Files](notices/windows-numerics-0.3.1/) |
| [windows-result 0.4.1](https://crates.io/crates/windows-result/0.4.1) | MIT OR Apache-2.0 | [Files](notices/windows-result-0.4.1/) |
| [windows-strings 0.5.1](https://crates.io/crates/windows-strings/0.5.1) | MIT OR Apache-2.0 | [Files](notices/windows-strings-0.5.1/) |
| [windows-sys 0.52.0](https://crates.io/crates/windows-sys/0.52.0) | MIT OR Apache-2.0 | [Files](notices/windows-sys-0.52.0/) |
| [windows-sys 0.59.0](https://crates.io/crates/windows-sys/0.59.0) | MIT OR Apache-2.0 | [Files](notices/windows-sys-0.59.0/) |
| [windows-sys 0.61.2](https://crates.io/crates/windows-sys/0.61.2) | MIT OR Apache-2.0 | [Files](notices/windows-sys-0.61.2/) |
| [windows-targets 0.52.6](https://crates.io/crates/windows-targets/0.52.6) | MIT OR Apache-2.0 | [Files](notices/windows-targets-0.52.6/) |
| [windows-threading 0.2.1](https://crates.io/crates/windows-threading/0.2.1) | MIT OR Apache-2.0 | [Files](notices/windows-threading-0.2.1/) |
| [windows_x86_64_gnu 0.52.6](https://crates.io/crates/windows_x86_64_gnu/0.52.6) | MIT OR Apache-2.0 | [Files](notices/windows_x86_64_gnu-0.52.6/) |
| [winit 0.30.13](https://crates.io/crates/winit/0.30.13) | Apache-2.0 | [Files](notices/winit-0.30.13/) |
| [winnow 1.0.5](https://crates.io/crates/winnow/1.0.5) | MIT | [Files](notices/winnow-1.0.5/) |
| [wnaf 0.14.1](https://crates.io/crates/wnaf/0.14.1) | Apache-2.0 OR MIT | [Files](notices/wnaf-0.14.1/) |
| [writeable 0.6.4](https://crates.io/crates/writeable/0.6.4) | Unicode-3.0 | [Files](notices/writeable-0.6.4/) |
| [x11-dl 2.21.0](https://crates.io/crates/x11-dl/2.21.0) | MIT | [Files](notices/x11-dl-2.21.0/) |
| [x11rb 0.13.2](https://crates.io/crates/x11rb/0.13.2) | MIT OR Apache-2.0 | [Files](notices/x11rb-0.13.2/) |
| [x11rb-protocol 0.13.2](https://crates.io/crates/x11rb-protocol/0.13.2) | MIT OR Apache-2.0 | [Files](notices/x11rb-protocol-0.13.2/) |
| [x25519-dalek 3.0.0](https://crates.io/crates/x25519-dalek/3.0.0) | BSD-3-Clause | [Files](notices/x25519-dalek-3.0.0/) |
| [xcursor 0.3.12](https://crates.io/crates/xcursor/0.3.12) | MIT | [Files](notices/xcursor-0.3.12/) |
| [xkbcommon-dl 0.4.2](https://crates.io/crates/xkbcommon-dl/0.4.2) | MIT | [Files](notices/xkbcommon-dl-0.4.2/) |
| [xkeysym 0.2.1](https://crates.io/crates/xkeysym/0.2.1) | MIT OR Apache-2.0 OR Zlib | [Files](notices/xkeysym-0.2.1/) |
| [xml-rs 0.8.29](https://crates.io/crates/xml-rs/0.8.29) | MIT | [Files](notices/xml-rs-0.8.29/) |
| [xml5ever 0.40.0](https://crates.io/crates/xml5ever/0.40.0) | MIT OR Apache-2.0 | [Files](notices/xml5ever-0.40.0/) |
| [xmlwriter 0.1.0](https://crates.io/crates/xmlwriter/0.1.0) | MIT | [Files](notices/xmlwriter-0.1.0/) |
| [yeslogic-fontconfig-sys 6.0.2](https://crates.io/crates/yeslogic-fontconfig-sys/6.0.2) | MIT | [Files](notices/yeslogic-fontconfig-sys-6.0.2/) |
| [yoke 0.8.4](https://crates.io/crates/yoke/0.8.4) | Unicode-3.0 | [Files](notices/yoke-0.8.4/) |
| [yoke-derive 0.8.4](https://crates.io/crates/yoke-derive/0.8.4) | Unicode-3.0 | [Files](notices/yoke-derive-0.8.4/) |
| [zerocopy 0.8.66](https://crates.io/crates/zerocopy/0.8.66) | BSD-2-Clause OR Apache-2.0 OR MIT | [Files](notices/zerocopy-0.8.66/) |
| [zerofrom 0.1.8](https://crates.io/crates/zerofrom/0.1.8) | Unicode-3.0 | [Files](notices/zerofrom-0.1.8/) |
| [zerofrom-derive 0.1.8](https://crates.io/crates/zerofrom-derive/0.1.8) | Unicode-3.0 | [Files](notices/zerofrom-derive-0.1.8/) |
| [zeroize 1.9.2](https://crates.io/crates/zeroize/1.9.2) | Apache-2.0 OR MIT | [Files](notices/zeroize-1.9.2/) |
| [zerotrie 0.2.5](https://crates.io/crates/zerotrie/0.2.5) | Unicode-3.0 | [Files](notices/zerotrie-0.2.5/) |
| [zerovec 0.11.9](https://crates.io/crates/zerovec/0.11.9) | Unicode-3.0 | [Files](notices/zerovec-0.11.9/) |
| [zerovec-derive 0.11.7](https://crates.io/crates/zerovec-derive/0.11.7) | Unicode-3.0 | [Files](notices/zerovec-derive-0.11.7/) |
| [zmij 1.0.23](https://crates.io/crates/zmij/1.0.23) | MIT | [Files](notices/zmij-1.0.23/) |
| [zune-core 0.5.6](https://crates.io/crates/zune-core/0.5.6) | MIT OR Apache-2.0 OR Zlib | [Files](notices/zune-core-0.5.6/) |
| [zune-jpeg 0.5.19](https://crates.io/crates/zune-jpeg/0.5.19) | MIT OR Apache-2.0 OR Zlib | [Files](notices/zune-jpeg-0.5.19/) |
