#![no_std]
#![doc(html_logo_url = "https://avatars.githubusercontent.com/u/46717278")]
// bindgen generated code
#![allow(unnecessary_transmutes)]

pub mod c_types;
mod fmt;
pub mod include;

#[cfg(feature = "sys-logs")]
#[no_mangle]
extern "C" fn __esp_radio_printf(tag: *const core::ffi::c_char, msg: *const core::ffi::c_char) {
    unsafe {
        info!("{} {}", core::ffi::CStr::from_ptr(tag).to_str().unwrap(), core::ffi::CStr::from_ptr(msg).to_str().unwrap());
    }
}

#[cfg(not(feature = "sys-logs"))]
#[no_mangle]
extern "C" fn __esp_radio_printf(_tag: *const core::ffi::c_char, _msg: *const core::ffi::c_char) {
    // nothing
}

// Groundhog fork — partial blob bump for the ESP32-S3 WiFi+BLE coex RX-fragment
// crash. `libnet80211.a` + `libpp.a` are bumped from v5.5.3 to esp32-wifi-lib
// `release/v5.5` @ 22bb3517b087 (carries "Drop broadcast fragmented frames",
// 2026-06-22), fixing the `ppRxFragmentProc` fault under coex (esp-idf #17766).
// The other blobs — including `libwpa_supplicant.a` and `libcoexist.a` — stay at
// v5.5.3.
//
// The bumped `net80211` drops `esp_wifi_skip_supp_pmkcaching`, which the kept
// v5.5.3 `libwpa_supplicant.a` still references; provide it here so the link
// resolves. `false` = "do not skip supplicant PMK caching" (the v5.5.3 default),
// so the WPA2 association path is unchanged. Delete this fork once a coherent
// ESP-IDF >= v5.5.5 (matched set) ships.
#[no_mangle]
extern "C" fn esp_wifi_skip_supp_pmkcaching() -> bool {
    false
}
