use crate::polygon::Shape::Shape;
use crate::polygon::ShapeV2;

#[derive(Debug)]
pub struct Polygon {
    name: String,
    shape_type: Option<Shape>,
    area: f64,
    perimeter: f64,
}
impl Polygon {
    pub fn new(name: String, shape_type: Option<Shape>, area: f64, perimeter: f64) -> Self { // I was thinking of using generis from Object, but it would be complex i will do tht when they teach generics
        Self {
            name,
            shape_type,
            area,
            perimeter,
        }
    }
    pub fn calculate_area(&mut self)->f32{
        match self.shape_type {
            None=>{println!("No shape type setting to 0");
                self.area=0.0;
            },
            Some(Shape::SQUARE(s))=> { self.area = (s * s) as f64; },
            Some(Shape::RECTANGLE(l,w))=> { self.area= (l * w) as f64 },
            Some(Shape::TRIANGLE(a,b,c))=>{self.area = ((a + b + c) / 2.0) as f64 },
            Some(Shape::CIRCLE{r})=>{self.area= (3.14 * r * r) as f64 }
        }
        self.area as f32
    }
}