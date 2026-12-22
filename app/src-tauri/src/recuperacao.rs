//! Recovery when WebView2 (what draws the windows) dies while the app keeps running.
//!
//! WebView2 lives in processes of its own. If something ends them, the windows stay open but blank,
//! and neither Tauri nor WebView2 brings them back: the app has to react to `ProcessFailed`.
//! - Only the page's process died: reload the page.
//! - The whole browser died: every webview is gone for good, so the app starts again
//!   (in the tray only, if the window was hidden).

use crate::{bandeja, bloqueio, inicio, teclado::K86};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
};
use webview2_com::ProcessFailedEventHandler;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};

/// Tells the new process how many restarts in a row came before it.
const VARIAVEL: &str = "K86_RECUPERACOES";
/// Failures further apart than this are not "in a row".
const JANELA: Duration = Duration::from_secs(60);
const LIMITE: u32 = 3;

static INICIO: OnceLock<Instant> = OnceLock::new();
/// The browser's death is reported once per window; only the first one counts.
static REINICIANDO: AtomicBool = AtomicBool::new(false);

/// Number of the next attempt, or None if it already failed too many times in a row.
fn proxima(anteriores: u32, desde_a_ultima: Duration) -> Option<u32> {
    let n = if desde_a_ultima < JANELA { anteriores + 1 } else { 1 };
    (n <= LIMITE).then_some(n)
}

/// Starts watching the two windows. Call after both exist.
pub fn vigiar(app: &AppHandle) {
    INICIO.get_or_init(Instant::now);
    for rotulo in ["main", bandeja::POPUP] {
        let Some(w) = app.get_webview_window(rotulo) else { continue };
        let janela = w.clone();
        let _ = w.with_webview(move |p| {
            let recargas = Mutex::new((0u32, Instant::now()));
            let ao_falhar = ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let mut tipo = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                if let Some(a) = args { unsafe { a.ProcessFailedKind(&mut tipo)?; } }
                match tipo {
                    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => reiniciar(janela.app_handle()),
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => {
                        let mut r = recargas.lock().unwrap();
                        match proxima(r.0, r.1.elapsed()) {
                            Some(n) => { *r = (n, Instant::now()); let _ = janela.reload(); }
                            None => reiniciar(janela.app_handle()),
                        }
                    }
                    // GPU, utility and the like: WebView2 replaces them by itself
                    _ => {}
                }
                Ok(())
            }));
            let mut token = 0;
            unsafe {
                if let Ok(wv) = p.controller().CoreWebView2() { let _ = wv.add_ProcessFailed(&ao_falhar, &mut token); }
            }
        });
    }
}

fn reiniciar(app: &AppHandle) {
    if REINICIANDO.swap(true, Ordering::SeqCst) { return; }
    // without a window there is nowhere to click to unlock the keys
    bloqueio::desligar();
    let app = app.clone();
    std::thread::spawn(move || {
        // gives whatever is ending the processes time to finish (including Windows signing out)
        std::thread::sleep(Duration::from_secs(1));
        if unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0 { return; }
        // never cut a write to the keyboard in half
        app.state::<Arc<K86>>().esperar_fila();

        let anteriores = std::env::var(VARIAVEL).ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let ligado_ha = INICIO.get().map(|i| i.elapsed()).unwrap_or_default();
        let Some(n) = proxima(anteriores, ligado_ha) else {
            app.dialog()
                .message("Microsoft Edge WebView2, which draws this app’s window, keeps closing. K86 Studio will close now; try opening it again later.")
                .title("K86 Studio")
                .kind(MessageDialogKind::Error)
                .blocking_show();
            app.exit(1);
            return;
        };
        let a = app.clone();
        let _ = app.run_on_main_thread(move || {
            let visivel = a.get_webview_window("main")
                .is_some_and(|w| w.is_visible().unwrap_or(true) && !w.is_minimized().unwrap_or(false));
            // also frees the single-instance lock, otherwise the new process would hand over to this one and quit
            a.cleanup_before_exit();
            if let Ok(exe) = std::env::current_exe() {
                let mut c = std::process::Command::new(exe);
                c.env(VARIAVEL, n.to_string());
                if !visivel { c.arg(inicio::OCULTO); }
                let _ = c.spawn();
            }
            std::process::exit(0);
        });
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn desiste_apos_falhas_seguidas() {
        let logo = Duration::from_secs(5);
        assert_eq!(proxima(0, logo), Some(1));
        assert_eq!(proxima(2, logo), Some(3));
        assert_eq!(proxima(3, logo), None);
    }

    #[test]
    fn falha_isolada_zera_a_conta() {
        assert_eq!(proxima(3, JANELA), Some(1));
    }
}
