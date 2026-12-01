//std
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime};
//non std
use barricade_sdk::window_manage::app::{Anchor, AppType, BarricadeApp};
use gtk_layer_shell::Layer;
use ui::Ui;

mod lib;
mod ui;
mod widgets;

fn main() -> anyhow::Result<()> {
    let barricade = BarricadeApp::new(
        "ru.bst.Barricade.sound",
        AppType::Popup,
        Layer::Overlay,
        Anchor::TopRight,
        15,
    );

    barricade.run_popup(
        |args| lib::flags::parse(args), // парсер аргументов командной строки -> Result<bool, glib::Error>
        |win, gtk_app| {
            let _ui = Ui::new(win, gtk_app);
        },
    )
}
