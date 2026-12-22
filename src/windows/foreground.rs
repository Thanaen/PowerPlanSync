//! Une fenêtre ouverte derrière une autre reçoit `WM_ACTIVATE` sans être au premier plan. Quand
//! elle y passe ensuite, Windows ne lui envoie que `WM_NCACTIVATE` : GPUI laisse alors UI
//! Automation croire que la fenêtre n'a pas le focus, et le Narrateur n'annonce plus rien.

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CWPSTRUCT, CallNextHookEx, GetForegroundWindow, SendMessageW, SetWindowsHookExW, WA_ACTIVE,
    WH_CALLWNDPROC, WM_ACTIVATE, WM_NCACTIVATE,
};

/// Protège les fenêtres du thread courant, jusqu'à la fin de ce thread.
pub fn announce_late_activation() -> windows::core::Result<()> {
    unsafe {
        SetWindowsHookExW(
            WH_CALLWNDPROC,
            Some(repeat_activation),
            None,
            GetCurrentThreadId(),
        )
    }
    .map(|_| ())
}

unsafe extern "system" fn repeat_activation(code: i32, sender: WPARAM, message: LPARAM) -> LRESULT {
    if code >= 0 {
        let message = unsafe { &*(message.0 as *const CWPSTRUCT) };
        // Une activation ordinaire passe aussi par ici : GPUI admet de la recevoir deux fois.
        if message.message == WM_NCACTIVATE
            && message.wParam.0 != 0
            && unsafe { GetForegroundWindow() } == message.hwnd
        {
            let active = WPARAM(WA_ACTIVE as usize);
            unsafe { SendMessageW(message.hwnd, WM_ACTIVATE, Some(active), Some(LPARAM(0))) };
        }
    }
    unsafe { CallNextHookEx(None, code, sender, message) }
}
