#[derive(Debug)]
pub enum Shape{
    SQUARE (f32),
    RECTANGLE(f32,f32),
    TRIANGLE(f32,f32,f32),
    CIRCLE{r:f32}
}