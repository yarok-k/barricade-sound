use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use crate::widgets::{
    sink_control::SinkController,
    mic_cintrol::MicController,
    player::Player
};

use barricade_sdk::widget_manage::widget::WidgetTrait;

pub struct Ui {}

impl Ui {
    pub fn new(
        window: &gtk::ApplicationWindow,
        app: &gtk::Application,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // тестовый размер окна 200x200
        window.set_size_request(200, 200);
        window.set_default_size(200, 200);

        let main_container = gtk::Box::new(gtk::Orientation::Vertical,0);
        main_container.style_context().add_class("barricade_applet_background");
        // main_container.set_hexpand(true);
        window.add(&main_container);
        // виджет для настройки звука системы (применяется к default sink)
        let mut sink_controller = SinkController::new()?;
        main_container.pack_start(&sink_controller.container, false, false,0);

        let mut mic_controller = MicController::new()?;
        main_container.pack_start(&mic_controller.container, false, false,0);

        let mut player = Player::new()?;
        main_container.pack_start(&player.container, false, false,0);


        let sink_controller_rc = Rc::new(RefCell::new(sink_controller));
        let mic_controller_rc = Rc::new(RefCell::new(mic_controller));
        let player_rc = Rc::new(RefCell::new(player));

        gtk::glib::timeout_add_local(std::time::Duration::from_millis(500), move || {
            sink_controller_rc.borrow_mut().update();
            mic_controller_rc.borrow_mut().update();
            player_rc.borrow_mut().update();
            gtk::glib::ControlFlow::Continue
        });
        Ok(Self {})
    }
}
