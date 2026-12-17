use crate::game::Country::Country;

pub struct GameMap {
    maat: Vec<Country>,
}

impl GameMap {
    pub fn new() -> Self {
        Self {
            maat: vec![
                Country::new(String::from("Denmark"), 6_000_000, 50_000, vec![], false),
                Country::new(String::from("Finland"), 5_600_000, 900_000, vec![], false),
                Country::new(String::from("Norway"), 5_500_000, 100_000, vec![], false),
                Country::new(String::from("Sweden"), 10_000_000, 200_000, vec![], false),
            ],
        }
    }

    pub fn get_country_by_index(&mut self, i: usize) -> &mut Country {
        match self.maat.get_mut(i) {
            Some(country) => country,
            None => {
                panic!("No such country.");
            }
        }
    }

    pub fn get_country_by_name(&self, name: &str) -> Option<&Country> {
        for country in self.maat.iter() {
            if country.get_name() == name {
                return Some(country);
            }
        }
        return None;
    }

    pub fn list_countries(&self) {
        for (i, country) in self.maat.iter().enumerate() {
            println!("{}) {}", i + 1, country.get_name());
        }
    }

    pub fn get_countries(&self) -> &Vec<Country> {
        &self.maat
    }

    pub fn set_countries(&mut self, countries: Vec<Country>) {
        self.maat = countries;
    }

    pub fn other_countries_turn(&mut self, player_name: &str) {
        for country in self.maat.iter_mut() {
            if !country.get_is_conquered() && country.get_name() != player_name {
                country.expand_army();
            }
        }
    }

    pub fn victory(&self, player_name: &str) -> bool {
        for country in &self.maat {
            if country.get_name() == player_name {
                continue;
            }
            if !country.get_is_conquered() {
                return false;
            }
        }
        true
    }
}
