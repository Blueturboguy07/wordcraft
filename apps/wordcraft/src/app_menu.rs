//! macOS: the app menu, with a Quit (⌘Q) that asks about unsaved changes.
//!
//! winit's default menu sends Quit straight to `-[NSApplication terminate:]`, which ends the process
//! without asking the app. This menu has the same items, but its Quit is a request that the app
//! handles in its next frame (`apple_events::poll`), like Quit in the Dock menu. The suite's
//! `craft_menu::mac::install_app_menu` closes the root window instead, which is only one of
//! WordCraft's document windows.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

const QUIT: &str = "app.quit";

/// Quit was chosen, and no frame has handled it yet.
static QUIT_CHOSEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// The installed menu. muda's items must outlive the native menu that shows them.
    static MENU: RefCell<Option<Menu>> = const { RefCell::new(None) };
}

/// Replace winit's app menu. Call it once, from the eframe app creator: winit builds its menu
/// before that. On an error winit's menu stays.
pub fn install(ctx: &egui::Context) -> muda::Result<()> {
    let app_menu = Submenu::new("WordCraft", true);
    app_menu.append_items(&[
        &PredefinedMenuItem::about(Some("About WordCraft"), None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::services(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(Some("Hide WordCraft")),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id(QUIT, "Quit WordCraft", true, Some(Accelerator::new(Modifiers::META, Code::KeyQ))),
    ])?;
    let menu = Menu::new();
    menu.append(&app_menu)?;
    menu.init_for_nsapp();
    let ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if e.id.as_ref() == QUIT {
            QUIT_CHOSEN.store(true, Ordering::SeqCst);
            // A menu choice is not window input, so nothing else wakes egui.
            ctx.request_repaint();
        }
    }));
    MENU.set(Some(menu));
    Ok(())
}

/// True once for each time that Quit was chosen.
pub fn take_quit() -> bool {
    QUIT_CHOSEN.swap(false, Ordering::SeqCst)
}
