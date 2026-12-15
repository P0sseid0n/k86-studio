//! Knob turns the keyboard handles itself, seen by the app.
//! With "Scroll" the keyboard sends a mouse wheel straight to Windows (knob.rs, GIROS_KB), without
//! the `05 80` event: the app only learns about the turn through Raw Input, which receives the
//! wheel even with the window out of focus and says which device sent it. Only wheels from the
//! K86 (VID 3151, over cable, 2.4G or Bluetooth) become a `knob` event, which only moves the
//! drawing: the scroll itself was already done by the keyboard.
//!
//! Raw Input keeps one target window per device type in the process: registering the mouse here
//! takes it from tao, which only used it for `DeviceEvent`s Tauri does not use.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// One notch of the wheel (WHEEL_DELTA).
const NOTCH: i32 = 120;

fn largo(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

/// The device's path, e.g. `\\?\HID#VID_3151&PID_4015&MI_01&Col02#...`.
fn nome(h: HANDLE) -> String {
    unsafe {
        let mut n = 0u32;
        GetRawInputDeviceInfoW(h, RIDI_DEVICENAME, null_mut(), &mut n);
        if n == 0 { return String::new(); }
        let mut b = vec![0u16; n as usize];
        if GetRawInputDeviceInfoW(h, RIDI_DEVICENAME, b.as_mut_ptr() as _, &mut n) == u32::MAX { return String::new(); }
        String::from_utf16_lossy(&b).trim_end_matches('\0').to_lowercase()
    }
}

/// Same rule as teclado.rs: USB (cable and receiver) and Bluetooth.
fn e_do_k86(nome: &str) -> bool { nome.contains("vid_3151") || nome.contains("vid&023151") }

pub fn iniciar(emitir: impl Fn(Value) + Send + 'static) {
    std::thread::spawn(move || unsafe {
        let inst = GetModuleHandleW(null());
        // the system's "Message" class: a message-only window whose messages go to DefWindowProc
        let classe = largo("Message");
        let janela = CreateWindowExW(0, classe.as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), inst, null());
        if janela.is_null() { return; }
        // generic desktop, mouse; INPUTSINK: also with the window out of focus
        let rid = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: RIDEV_INPUTSINK, hwndTarget: janela };
        if RegisterRawInputDevices(&rid, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) == 0 { return; }

        // device handle -> is it the K86 (the handle stays the same while the device is plugged in)
        let mut conhecidos: HashMap<usize, bool> = HashMap::new();
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_INPUT {
                let mut ri: RAWINPUT = std::mem::zeroed();
                let mut n = std::mem::size_of::<RAWINPUT>() as u32;
                let lido = GetRawInputData(msg.lParam as HRAWINPUT, RID_INPUT, &mut ri as *mut _ as _, &mut n,
                    std::mem::size_of::<RAWINPUTHEADER>() as u32);
                if lido != u32::MAX && ri.header.dwType == RIM_TYPEMOUSE {
                    let b = ri.data.mouse.Anonymous.Anonymous;
                    if b.usButtonFlags as u32 & RI_MOUSE_WHEEL != 0 {
                        let k86 = *conhecidos.entry(ri.header.hDevice as usize).or_insert_with(|| e_do_k86(&nome(ri.header.hDevice)));
                        let delta = b.usButtonData as i16 as i32;
                        if k86 && delta != 0 {
                            // wheel down = turn right (knob.rs: turning right scrolls the page down)
                            let n = if delta < 0 { 1 } else { 0 };
                            for _ in 0..(delta.abs() / NOTCH).clamp(1, 5) { emitir(json!({ "t": "knob", "n": n })); }
                        }
                    }
                }
            }
            DispatchMessageW(&msg);
        }
    });
}
