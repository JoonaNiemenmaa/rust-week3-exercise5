use crate::game::Country::Country;

pub struct Player {
    country: Country,
}

impl Player {
    pub fn new(country: Country) -> Self {
        Player { country: country }
    }

    pub fn get_country(&self) -> &Country {
        &self.country
    }

    pub fn inspect(&self) {
        println!("An inspection has been completed..");
        println!("Country information:");
        self.country.print();
    }

    pub fn conquer_nation(&mut self, target: &mut Country, _why_is_this_needed: String) {
        if target.get_name() == self.country.get_name() {
            println!("Even your sick desires need boundaries.");
            return;
        }
        if target.get_is_conquered() {
            println!("Country has already been conquered!");
            return;
        }

        if self.country.get_army_size() == target.get_army_size() {
            println!("The war has ended in a draw.");
            return;
        }

        if self.country.get_army_size() > target.get_army_size() {
            let mut conquered = self.country.get_conquered_nations().clone();
            conquered.push(String::from(target.get_name()));
            self.country.set_conquered_nations(conquered);
            target.set_is_conquered(true);
            self.country
                .set_population(self.country.get_population() + target.get_population());
            self.country
                .set_army_size(self.country.get_army_size() + target.get_army_size());
            println!("You have conquered {}", target.get_name());
        } else {
            self.country.set_is_conquered(true);
            println!("You have lost your war against Finland. You have been conquered.");
        }
    }

    pub fn expand_army(&mut self) {
        self.country.expand_army();
    }
}
