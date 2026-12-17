mod game;

use std::io;

use crate::game::{GameMap::GameMap, Player::Player};

fn main() {
    let mut game_map = GameMap::new();

    println!("| 1) Finland | 2) Sweden | 3) Norway | 4) Denmark |");
    println!("Choose your country: ");

    let mut syöte = String::new();

    io::stdin()
        .read_line(&mut syöte)
        .expect("Virhe luetessa syötevirtaa");

    let valinta: usize = syöte.trim().parse().expect("Error parsing choice");

    let mut player = Player::new(
        match game_map.get_country_by_name(match valinta {
            1 => "Finland",
            2 => "Sweden",
            3 => "Norway",
            4 => "Denmark",
            _ => "",
        }) {
            Some(country) => country.clone(),
            None => {
                println!("No such country. Exiting.");
                return;
            }
        },
    );

    loop {
        println!("| Inspection on your own nation? | y = yes | n = no |");

        syöte.clear();

        io::stdin()
            .read_line(&mut syöte)
            .expect("Virhe luetessa syötevirtaa");

        match syöte.trim() {
            "y" => player.inspect(),
            "n" => println!("The leader is confident. No inspection needed."),
            _ => println!("Unknown choice. Exiting."),
        };

        println!("| 1) Spy on a country | 2) Invade a country | 3) Expand military |");

        syöte.clear();

        io::stdin()
            .read_line(&mut syöte)
            .expect("Virhe luetessa syötevirtaa");

        let valinta: u32 = syöte.trim().parse().expect("Error parsing choice");

        match valinta {
            0 => break,
            1 => {
                game_map.list_countries();

                syöte.clear();

                io::stdin()
                    .read_line(&mut syöte)
                    .expect("Virhe luetessa syötevirtaa");

                let choice: usize = match syöte.trim().parse() {
                    Ok(choice) => choice,
                    Err(_) => continue,
                };

                let choice = game_map.get_country_by_index(if choice > 0 {
                    choice - 1
                } else {
                    println!("No such country.");
                    continue;
                });

                if choice.get_name() == player.get_country().get_name() {
                    println!("You can't spy on your own nation!");
                    continue;
                }
                println!("Espionage successful.");

                println!("Country information:");
                choice.print();
            }
            2 => {
                game_map.list_countries();

                syöte.clear();

                io::stdin()
                    .read_line(&mut syöte)
                    .expect("Virhe luetessa syötevirtaa");

                let choice: usize = match syöte.trim().parse() {
                    Ok(choice) => choice,
                    Err(_) => continue,
                };

                let choice = game_map.get_country_by_index(if choice > 0 {
                    choice - 1
                } else {
                    println!("No such country.");
                    continue;
                });

                player.conquer_nation(choice, String::new());
            }
            3 => {
                player.expand_army();
            }
            _ => println!("Invalid game input. Try again."),
        };

        if game_map.victory(player.get_country().get_name()) {
            println!("You have conquered all your targets. Good work, comrade!");
            break;
        }

        if player.get_country().get_is_conquered() {
            println!("Game over!");
            break;
        }

        game_map.other_countries_turn(player.get_country().get_name());
    }
}
