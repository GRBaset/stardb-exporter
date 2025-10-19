use std::path::PathBuf;

use crate::{
    app::{App, Message, State},
    games::Game,
};

pub fn show(ui: &mut egui::Ui, savefile_str: &str, app: &App) {
    let mut savefile_str = savefile_str.to_string();

    if ui.button("Honkai: Star Rail").clicked() {
        app.message_tx.send(Message::Game(Game::Hsr)).unwrap();
    }

    if ui.button("Genshin Impact").clicked() {
        app.message_tx.send(Message::Game(Game::Gi)).unwrap();
    }

    if ui.button("Zenless Zone Zero").clicked() {
        app.message_tx.send(Message::Game(Game::Zzz)).unwrap();
    }

    ui.label("Savefile path (leave empty to avoid saving):");
    let savefile_field = ui.text_edit_singleline(&mut savefile_str);

    if savefile_field.lost_focus() {
        let savefile_path = if savefile_str != "" {
            Some(PathBuf::from(savefile_str.clone()))
        } else {
            None
        };

        app.message_tx
            .send(Message::SavefilePath(savefile_path))
            .unwrap();
    } else if savefile_field.changed() {
        app.message_tx
            .send(Message::GoTo(State::Menu(savefile_str)))
            .unwrap();
    }

    if ui
        .radio(
            !app.from_file,
            "Start new capture from game (and save it if savefile path is provided)",
        )
        .clicked()
    {
        app.message_tx.send(Message::FromFile(false)).unwrap();
    }

    if ui
        .radio(
            app.from_file,
            "Read capture from file (savefile path required)",
        )
        .clicked()
    {
        app.message_tx.send(Message::FromFile(true)).unwrap();
    }
}
