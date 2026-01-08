#[allow(unused)]

struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

impl User {
    fn new(email: String, username: String) -> User {
        User {
            email,
            username,
            active: true,
            sign_in_count: 1,
        }
    }

    fn User(email: String) -> User {
        User {
            email: email.clone(),
            username: Self::generate_username(email),
            active: true,
            sign_in_count: 1,
        }
    }

    fn generate_username(email: String) -> String {
        email.split('@').next().unwrap().to_string()
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn display(&self) {
        println!("Email: {}", self.email);
        println!("Username: {}", self.username);
        println!("Sign in count: {}", self.sign_in_count);
        println!("Active: {}", self.active);
    }
}

pub fn run() {
    // Struct Literal
    // let user1 = User {
    //     email: String::from("someone@example.com"),
    //     username: String::from("someusername123"),
    //     active: true,
    //     sign_in_count: 1,
    // };

    // From constructor
    // let user1 = User::new(String::from("someone@example.com"), String::from("someusername123"));
    
    // From constructor with default values
    let mut user1 = User::User(String::from("someone@example.com"));
    
    user1.display();
    user1.set_active(false);
    user1.display();
}