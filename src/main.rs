use std::{
    f64::consts::PI,
    fs::{self},
    time::Instant,
};

use serde::{Deserialize, Serialize};

// Creating user struct for mocking all users
struct User {
    name: String,
    id: u64,
    location: (f64, f64),
}

// Creating Rider struct for mocking riders
#[derive(Clone, Debug, Deserialize, Serialize, Default)]
struct Rider {
    name: String,
    id: u64,
    location: (f64, f64),
    available: bool,
}

const MAX_DRIVERS: usize = 100;

#[allow(unused_variables)]
fn main() {
    let file = match fs::read("drivers.json") {
        Ok(v) => v,
        Err(e) => vec![],
    };

    let mut drivers: [Rider; MAX_DRIVERS] = std::array::from_fn(|_| Rider::default());

    let mut drivers = vec![Rider::default(); 100];

    drivers = match serde_json::from_slice::<Vec<Rider>>(&file) {
        Ok(vec) => vec,
        Err(_e) => vec![],
    };

    let user = User {
        id: 1,
        name: "John Doe".to_string(),
        location: (28.71030513930695, 77.26462342001317), // User's location: (latitude, longitude)
    };

    // 28.71030513930695, 77.1763876577059 -- Azad Flyover
    // 28.710220415056, 77.17646906337033 -- Next To  Upper

    // Creating Some Mock Drivers Data
    // let drivers = vec![
    //     // 28.66818809870361, 77.31720128863591
    //     Rider {
    //         id: 1,
    //         name: "Driver A".to_string(),
    //         location: (28.710296434649383, 77.17601029760745),
    //         available: true,
    //     },
    //     // 28.710296434649383, 77.17601029760745
    //     // Rider {
    //     //     id: 2,
    //     //     name: "Driver B".to_string(),
    //     //     location: (0.5, 0.5),
    //     //     available: true,
    //     // },
    //     // Rider {
    //     //     id: 3,
    //     //     name: "Driver C".to_string(),
    //     //     location: (28.710220415056, 77.17646906337033),
    //     //     available: true,
    //     // },
    // ];

    // Finding the nearest driver and then matching if the we find a rider or not.
    let nearest_driver = find_nearest_driver(&user, &drivers);

    match nearest_driver {
        Some(rider) => {
            println!("Nearest Rider is {:#?}", rider);
            let distance_in_km = haversine(user.location, rider.location);
            println!("Distance to user : {:.2} KM", distance_in_km);
        }
        None => println!("Couldnt find any riders."),
    }
}

// Implement Distance between Rider and User.
fn calculate_distance(loc1: (f64, f64), loc2: (f64, f64)) -> f64 {
    // Making it easier to work the values.
    let (lat1, lon1) = loc1;
    let (lat2, lon2) = loc2;

    // Implement the logic to calculate the distance betwwen two points without account the earth's curvature.
    ((lat1 - lat2).powf(2.0) + (lon1 - lon2).powf(2.0)).sqrt()
}

// Implement Finding nearest driver near the User.
fn find_nearest_driver(user: &User, driver: &[Rider]) -> Option<Rider> {
    // Create a None Rider incase there is no rider is available. Rare edge case.
    let init_time = Instant::now();

    // --FIXME--: Fix the for loop to use chains
    let nearest = driver
        .iter()
        .filter(|r| r.available)
        .map(|r| {
            let dist = calculate_distance(user.location, r.location);
            // let dist = haversine(user.location, r.location);
            (dist, r)
        })
        .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(_, r)| r.clone());

    let time_taken = Instant::now() - init_time;

    println!("Time Take to find rider: {:#?}", &time_taken);

    nearest // Returning None if no driver is available & If available sending the the nearest driver nearest to user.
}

// Up next implement Haversine Formula to get the actual distance in km / meter

// --Todo--: Implement Haversine Formula



// Magic Stuff , didnt understand a thing here.
fn haversine(loc1: (f64, f64), loc2: (f64, f64)) -> f64 {
    let radius_earth_km = 6371.0;

    let (lat1, lon1) = loc1;
    let (lat2, lon2) = loc2;

    let lat1_rad = to_radians(lat1);
    let lon1_rad = to_radians(lon1);
    let lat2_rad = to_radians(lat2);
    let lon2_rad = to_radians(lon2);

    let dlat = lat2_rad - lat1_rad;
    let dlon = lon2_rad - lon1_rad;

    let a =
        (dlat / 2.0).sin().powi(2) + lat1_rad.cos() * lat2_rad.cos() * (dlon / 2.0).sin().powi(2);

    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    radius_earth_km * c
}

fn to_radians(degree: f64) -> f64 {
    degree * PI / 180.0
}





// Takes 540ns to find nearest drivers based on availablity and distance to user. 
// Total Drivers Counts used: 100