use flate2::{Compression, write::GzEncoder};

use iced::{
    Alignment, Element,
    widget::{button, column, container, text},
};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

fn main() -> iced::Result {
    iced::application(Compressor::default, update, view)
        .subscription(subscription)
        .run()
}

struct Compressor {
    dropped_file: Option<PathBuf>,
    status: String,
}

impl Default for Compressor {
    fn default() -> Self {
        Self {
            dropped_file: None,
            status: "Drop a file".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    FileDropped(PathBuf),
    CompressPressed,
}

fn view<'a>(state: &'a Compressor) -> Element<'a, Message> {
    let file_text = match &state.dropped_file {
        Some(path) => path.display().to_string(),
        None => "Drop a file here".to_string(),
    };

    container(
        column![
            text(file_text),
            button("Compress").on_press(Message::CompressPressed),
            text(&state.status),
        ]
        .spacing(20)
        .align_x(Alignment::Center),
    )
    .width(iced::Length::Fill)
    .height(iced::Length::Fill)
    .center_x(iced::Length::Fill)
    .center_y(iced::Length::Fill)
    .into()
}

fn subscription(_: &Compressor) -> iced::Subscription<Message> {
    iced::window::events().filter_map(|(_id, event)| {
        println!("WINDOW EVENT: {:?}", event);

        match event {
            iced::window::Event::FileDropped(path) => {
                println!("DROP DETECTED: {:?}", path);
                Some(Message::FileDropped(path))
            }
            _ => None,
        }
    })
}
fn update(state: &mut Compressor, message: Message) {
    match message {
        Message::FileDropped(path) => {
            state.dropped_file = Some(path);
            state.status = "Compression...".to_string();
            println!("checking the state{}", state.status);
        }
        Message::CompressPressed => {
            if let Some(path) = state.dropped_file.clone() {
                state.status = "Compressing...".to_string();

                match compress_file(path) {
                    Ok(_) => state.status = "Done ✔".to_string(),
                    Err(e) => state.status = format!("Error: {}", e),
                }
            } else {
                state.status = "No file selected".to_string();
            }
        }
    }
}

fn compress_file(path: PathBuf) -> Result<(), String> {
    let input = fs::read(&path).map_err(|x| x.to_string())?;
    let output_path = path.with_extension(".gz");

    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&input).map_err(|x| x.to_string())?;

    let compressed = encoder.finish().map_err(|x| x.to_string())?;
    fs::write(output_path, compressed).map_err(|x| x.to_string())?;

    Ok(())
}
