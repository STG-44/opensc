//! Первая карта: MTF-расстановка, PCX-рельеф, JPG-поверхность и SMF-объекты.
include!("map_modules.rs");

fn main() {
    if let Err(error) = training::run() {
        eprintln!("Ошибка: {error}");
        std::process::exit(1);
    }
}
