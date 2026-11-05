#[derive(Debug)]
enum CoolAnimal {
    Platypus,
    Merlin,
    Rabbit,
    RoeDeer,
    Harpy,
}

fn issue18152() {
    use CoolAnimal::*;
    for animal in [Platypus, Merlin, Rabbit, RoeDeer, Harpy] {
        println!("Hello, {animal:?}");
    }
}
