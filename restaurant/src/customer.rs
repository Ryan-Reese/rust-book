use super::{back_of_house, front_of_house};

pub fn eat_at_restaurant() {
    front_of_house::hosting::add_to_waitlist();

    // front_of_house::hosting::add_to_waitlist();
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("wheat");
    println!("Meal = {meal:#?}");

    let order1 = back_of_house::Appetizer::Soup;
    let order2 = back_of_house::Appetizer::Salad;
}
