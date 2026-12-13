//! Fixed-rate movie input for the local Kiyru player. Window messages still
//! drive normal game controls. Only the optional native playback build connects.
//! CARRIAGE_PLAYBACK is a loopback port. Each port gets separate save slots.

use super::{Game, GameData};
use macroquad::prelude::*;
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
};

const FRAME_SECONDS: f32 = 1.0 / 30.0;

fn port() -> u16 {
    std::env::var("CARRIAGE_PLAYBACK")
        .expect("missing movie port")
        .parse()
        .expect("invalid movie port")
}

pub(super) fn isolate(mut data: GameData) -> GameData {
    if super::recording() {
        data.config.game_name = format!("carriage_run_playback_{}", port());
    }
    data
}

pub async fn run(game: &mut Game) -> std::io::Result<()> {
    let mut reply = TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port()))?;
    reply.set_nodelay(true)?;
    let mut commands = BufReader::new(reply.try_clone()?).lines();
    while let Some(line) = commands.next().transpose()? {
        let mut words = line.split_whitespace();
        let command = words.next().unwrap_or_default();
        let count = words.next().and_then(|word| word.parse().ok()).unwrap_or(1);
        match command {
            "step" => {
                for _ in 0..count {
                    draw(game, None).await?;
                }
                reply.write_all(b"ok\n")?;
            }
            "film" => {
                for _ in 0..count {
                    draw(game, Some(&mut reply)).await?;
                }
            }
            "state" => writeln!(
                reply,
                "{}",
                serde_json::json!({
                    "screen": format!("{:?}",game.session.screen),
                    "won": game.session.result.as_ref().map(|r|r.success),
                    "road": game.session.mission.as_ref().map(|m|serde_json::json!({
                        "distance": m.progress as i32, "goal":m.distance, "damage":m.damage_taken as i32,
                        "lost":m.cargo_lost as i32,"defeated":m.enemies_defeated, "foes":m.enemies.len(),
                        "hazards":m.hazards.len(),"special":m.special_meter as i32
                    }))
                })
            )?,
            "quit" => break,
            _ => {
                return Err(std::io::Error::other(format!(
                    "unknown playback command: {line}"
                )))
            }
        }
        if game.exit_requested() {
            break;
        }
    }
    Ok(())
}

async fn draw(game: &mut Game, film: Option<&mut TcpStream>) -> std::io::Result<()> {
    if macroquad_toolkit::menu::begin_frame() {
        game.update(FRAME_SECONDS);
        game.draw();
        macroquad_toolkit::menu::end_frame();
    }
    while let Some(event) = macroquad_toolkit::menu::take_event() {
        game.handle_menu(event);
    }
    let audio = game.audio.movie_frame();
    if let Some(film) = film {
        // Read before presenting; the swapped buffer is empty.
        film.write_all(&get_screen_data().bytes)?;
        film.write_all(&audio)?;
    }
    next_frame().await;
    Ok(())
}
