pub struct Country {
    nimi: String,
    väestö: i64,
    armeijan_koko: i64,
    valloitetut_maat: Vec<String>,
    is_conquered: bool,
}

impl Country {
    pub fn new(
        nimi: String,
        väestö: i64,
        armeijan_koko: i64,
        valloitetut_maat: Vec<String>,
        is_conquered: bool,
    ) -> Self {
        Country {
            nimi: nimi,
            väestö: väestö,
            armeijan_koko: armeijan_koko,
            valloitetut_maat: valloitetut_maat,
            is_conquered: is_conquered,
        }
    }

    pub fn get_name(&self) -> &String {
        &self.nimi
    }

    pub fn get_population(&self) -> &i64 {
        &self.väestö
    }

    pub fn set_population(&mut self, väestö: i64) {
        self.väestö = väestö;
    }

    pub fn get_army_size(&self) -> &i64 {
        &self.armeijan_koko
    }

    pub fn set_army_size(&mut self, armeijan_koko: i64) {
        self.armeijan_koko = armeijan_koko;
    }

    pub fn get_conquered_nations(&self) -> &Vec<String> {
        &self.valloitetut_maat
    }

    pub fn set_conquered_nations(&mut self, valloitetut_maat: Vec<String>) {
        self.valloitetut_maat = valloitetut_maat;
    }

    pub fn get_is_conquered(&self) -> bool {
        self.is_conquered
    }

    pub fn set_is_conquered(&mut self, is_conquered: bool) {
        self.is_conquered = is_conquered;
    }

    pub fn expand_army(&mut self) {
        if self.armeijan_koko + 50_000 <= self.väestö {
            self.armeijan_koko += 50_000;
        }
    }

    pub fn print(&self) {
        println!("Name: {}", self.nimi);
        println!("Population: {}", self.väestö);
        println!("Army size: {}", self.armeijan_koko);
    }
}

impl Clone for Country {
    fn clone(&self) -> Self {
        Country {
            nimi: String::from(&self.nimi),
            väestö: self.väestö,
            armeijan_koko: self.armeijan_koko,
            valloitetut_maat: self.valloitetut_maat.clone(),
            is_conquered: self.is_conquered,
        }
    }
}
