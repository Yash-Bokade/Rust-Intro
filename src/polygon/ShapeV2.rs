#[derive(Debug)]
pub enum ShapeV2<T>{
    SQUARE (T),
    RECTANGLE(T,T),
    TRIANGLE(T,T,T),
    CIRCLE{r:T}
}