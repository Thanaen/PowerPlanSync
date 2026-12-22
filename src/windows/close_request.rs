//! Pendant qu'il attend la réponse d'un autre processus, COM retire `WM_SYSCOMMAND` de la file
//! du thread et le jette, même avec un `IMessageFilter`. Une fermeture demandée pendant que la
//! fenêtre initialise UI Automation serait perdue (#59). COM ne lit pas `WM_CLOSE` : la demande
//! est remise dans la file sous cette forme, et la boucle principale la traite ensuite.

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, MSG, PM_REMOVE, PostMessageW, SC_CLOSE, SetWindowsHookExW, WH_GETMESSAGE,
    WM_CLOSE, WM_NULL, WM_SYSCOMMAND,
};

/// Windows réserve les quatre bits de poids faible de la commande.
const COMMAND_MASK: usize = 0xFFF0;

/// Protège les fenêtres du thread courant, jusqu'à la fin de ce thread.
pub fn survive_com_waits() -> windows::core::Result<()> {
    unsafe {
        SetWindowsHookExW(
            WH_GETMESSAGE,
            Some(repost_close),
            None,
            GetCurrentThreadId(),
        )
    }
    .map(|_| ())
}

unsafe extern "system" fn repost_close(code: i32, removal: WPARAM, message: LPARAM) -> LRESULT {
    if code >= 0 && removal.0 as u32 & PM_REMOVE.0 != 0 {
        // Windows passe ici le message qu'il vient de retirer, et accepte qu'il soit modifié.
        let message = unsafe { &mut *(message.0 as *mut MSG) };
        if message.message == WM_SYSCOMMAND
            && message.wParam.0 & COMMAND_MASK == SC_CLOSE as usize
            && unsafe { PostMessageW(Some(message.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
        {
            message.message = WM_NULL;
        }
    }
    unsafe { CallNextHookEx(None, code, removal, message) }
}
