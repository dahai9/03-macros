use macros::EnumFromDarling;

#[derive(EnumFromDarling, Debug)]
#[allow(dead_code)]
enum Direction<T> {
    Up(DirectionUp<T>),
    Down(i32),
}
#[allow(dead_code)]
#[derive(Debug)]
struct DirectionUp<T> {
    speed: T,
}
impl<T> DirectionUp<T> {
    #[allow(dead_code)]
    fn new(speed: T) -> Self {
        Self { speed }
    }
}

fn main() {
    let up: Direction<i32> = DirectionUp::new(10).into();
    let down: Direction<i32> = 10.into();
    println!("{:?} {:?}", up, down);
}
