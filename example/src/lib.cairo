#[derive(Drop, Serde)]
pub struct EH {
    #[key]
    pub k: felt252,
    pub v: u32,
}

#[derive(Drop, Serde, Introspect)]
pub struct Vec2 {
    pub x: u32,
    pub y: u32,
}
