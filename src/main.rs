use macroquad::prelude::*;
// first we will start with creating a struct for star
struct Spaceobject{ // usually structs are like blue prints in these cases
    // x and y axis positions
    x: f32, 
    y: f32,
    // radius 
    base_radius: f32, // base size that gets scaled
    //color of the body
    color: Color,
    // its mass
    mass: f32,
    // orbital angle
    //angle: f32,
    // how far its from the star
    // but these are just giving illusion of physics, we have to add the actual newton's gravitational laws
    //orbit_radius: f32,
    // orbital speed
    speed_x: f32,
    speed_y: f32,
    // Lets store relative positons instead of absolute
    rel_x: f32,
    rel_y: f32
}
impl Spaceobject{ // this is like adding func/methods to our struct
    fn new_star() -> Self{
        Self { 
            // x: screen_width()/2.0,
            // y: screen_height()/2.0,
            // removing the old way, and adding a new function to get the excat screen size,
            // so that we can print it at the center itself
            x: 0.0,
            y: 0.0,
            // half of screen_width and height means in the center
            base_radius: 0.03, // 3% of the screen size
            color: YELLOW,
            mass: 1000.0,
            // since start is static, all the below values will be 0
            // removing angle angle and orbit radius, just gona keep speed, both x and y
            // angle: 0.0,
            // orbit_radius: 0.0,
            speed_x: 0.0,
            speed_y:0.0,
            rel_x: 0.5,
            rel_y: 0.5
            // cnter of the screen
        }
    }
    // lets create functions for planet 
    fn new_planet() -> Self{
        Self { 
            // x: screen_width()/2.0 + 200.0, // start this away from the star
            // y: screen_height()/2.0,
            // removing the old way, and adding a new function to get the excat screen size,
            // so that we can print it at the center itself
            x: 0.0,
            y: 0.0,
            base_radius: 0.01, // 1% of screen size
            color: RED, 
            mass: 1.0, // keep the mass low or else the object will go out of the observable site,
            // angle: 0.0, // initally
            // orbit_radius: 150.0, // distance from the star
            speed_x: 0.0,
            speed_y: 0.8, // give it initial velocity to orbit
            rel_x: 0.7, 
            rel_y: 0.5
            // 70% from left and 50% from top
        }
    }
    // A new function to calculate the absolute positon with the relative postion and screen size
    fn update_position(&mut self, screen_width: f32, screen_height: f32){ 
        // if we minimize the screen the values will be close to zero, so to avoid that
        if screen_width > 10.0 && screen_height > 10.0{
            self.x = self.rel_x * screen_width;
            self.y = self.rel_y * screen_height;
        }
    }
    // to calculate scaled radius based on screen size
    fn get_scaled_radius(&self, screen_size: f32) -> f32{
        // to avoid the screen from being completely minimized
        let min_size = 100.0;
        self.base_radius * screen_size.max(min_size)
    }
    fn draw(&self, screen_size: f32){
        draw_circle(self.x, self.y, self.get_scaled_radius(screen_size), self.color);
        // draw function which has an in built function called draw_circle which draws a circle
    }
    // Lets calculate this shit gravity
    fn calculate_gravity(&self, other: &Spaceobject, screen_size: f32) -> (f32, f32){
        let g = 0.5; // a gravitation constant(adjusted for this 2d simulation)
        // lets start with calculating distance between bodies
        let dx = other.x - self.x;
        let dy = other.y - self.y;
        let distance_squared = dx*dx + dy*dy;
        let distance = distance_squared.sqrt();
        // to avoid 0 divison
        if distance < self.get_scaled_radius(screen_size) + other.get_scaled_radius(screen_size){
            return (0.0, 0.0);
        }
        // Newton's law of universal gravitation: F =G*(m1*m2)/ r^2
        let force = g * (self.mass*other.mass)/distance_squared;
        // convert force to x and y components
        let force_x = force*dx/distance;
        let force_y = force*dy/distance;
        (force_x, force_y)
    }
    // Now we will create a function to constantly change the values of planet
    // fn update_orbit(&mut self, center_x: f32, center_y: f32){
    //     self.angle += self.speed;
    //     self.x = center_x + self.orbit_radius * self.angle.cos(); // trig cos function
    //     self.y = center_y+ self.orbit_radius* self.angle.sin();
        // cos and sin are used to create circular motion
        /*angle.cos(): this gives x coordinates on unit circle
        angle.sin(): gies the y cordinates on unit circle
        we multiple it with orbital_radius to sacle the circle */
    //----------------------------------------------------------------------------------
    // update velocity and position based on force
    fn update_physics(&mut self, other: &Spaceobject, delta_time: f32, screen_width: f32, screen_height:f32, ){
        // only update physics if window is large enough
        if screen_width< 10.0 || screen_height<10.0{
            return; // skip physics when window is minized or very small
        }
        // calulate gravitation focre
        let screen_size = screen_width.min(screen_height);
        let (force_x, force_y) = self.calculate_gravity(other, screen_size);
        // we know, F = ma , a = m/F
        let accleration_x = force_x/ self.mass;
        let accleration_y = force_y/self.mass;
        // update velocity in each axis using a, but formula: v = v + a*t
        self.speed_x += accleration_x*delta_time;
        self.speed_y += accleration_y*delta_time;
        // now with velocity we will change the postion, x = x + v*t
        self.x += self.speed_x *delta_time;
        self.y += self.speed_y *delta_time;
        // Also update the relative positions
        if screen_width>0.0 && screen_height > 0.0{
        self.rel_x = self.x / screen_width;
        self.rel_y = self.y / screen_height;
            }
        }
    }
#[macroquad::main("Solar system")]
async fn main() {
    // creating a star
    let mut star = Spaceobject::new_star();
    // creating a planet
    let mut planet = Spaceobject::new_planet();
    // creating a time value which will be used to change the start of the objects accourding to it
    let mut last_time = get_time();
    // to tarck the changes in windows size
    let mut prev_screen_height = screen_height();
    let mut prev_screen_width = screen_width();
    // inital positon update
    star.update_position(prev_screen_width, prev_screen_height);
    planet.update_position(prev_screen_width, prev_screen_height);
    loop{
        clear_background(BLACK);
        // calulate time since last frame, i.e we will calculate time for every frame

        let current_time = get_time();
        let delta_time = (current_time- last_time) as f32; // we use this "as" to change the type of any expression
        last_time = current_time;

        // update the value only if window was resized
        let current_screen_width = screen_width();
        let current_screen_height = screen_height();
        let screen_size = current_screen_width.min(current_screen_height);

        // now we if check if the windows was resized by comparing with previous size
        if (current_screen_width != prev_screen_width || current_screen_height != prev_screen_height) && (current_screen_height> 10.0 && current_screen_width> 10.0){
            star.update_position(current_screen_width, current_screen_height);
            planet.update_position(current_screen_width, current_screen_height);
            prev_screen_width = current_screen_width;
            prev_screen_height = current_screen_height;
        }

        // using physics fun to change the state of planet
        planet.update_physics(&star, delta_time, current_screen_width, current_screen_height);
        if current_screen_width > 10.0 && current_screen_height> 10.0{
            star.draw(screen_size); // calling draw function to draw
            planet.draw(screen_size);
        }

        // an orbit
        //draw_circle_lines(star.x, star.y, 150.0, 0.8, GRAY);
        // display info
        draw_text(&format!("planet velocity: ({:.2}, {:.2})", planet.speed_x, planet.speed_y), 10.0, 20.0, 20.0,WHITE);
        draw_text(&format!("Distance: {:.2}", ((planet.x- star.x).powi(2)+ (planet.y- star.y).powi(2)).sqrt()), 10.0, 45.0, 20.0, WHITE);
        // Draw orbit path
        //draw_circle_lines(star.x, star.y, planet.orbit_radius, 0.7, GRAY); // it takes x,y of center, radius and thickness then color
        next_frame().await;
    }
}
