// Natural dependency in the game server: a ClientConnection cannot exist
// without the Player it belongs to. The connection borrows the player
// (rather than owning it), so the Player msut outlive connection
//
// This is enforced by the lifetime parameter `'a` in the ClientConnection struct.

/// The referenced data: a registered player account.
struct Player {
    id: u32,
    username: String,
}

impl Player {
    fn new(id: u32, username: &str) -> Self {
        Player {
            id,
            username: String::from(username),
        }
    }
}

// The dependent struct: holds a reference to a Player.
// The lifetime parameter `'a` ties this connection to the Player it
// borrows, so the compiler guarantees the connection can never outlive
// the player (no dangling references).
struct ClientConnection<'a> {
    player: &'a Player,
    
    room_id: u16,
    ticks_connected: u32,
}

impl<'a> ClientConnection<'a> {
    fn new(player: &'a Player, room_id: u16) -> Self {
        ClientConnection {
            player,
            room_id,
            ticks_connected: 0,
        }
    }

        
    fn tick(&mut self) {
        self.ticks_connected += 1;
    
    }
}

// Takes a ClientConnection and requires a lifetime parameter.

// The returned &str is tied to `'a` (the Player's lifetime), NOT to the
// short-lived borrow of `conn` itself. That means the username can still
// be used even after `conn` goes away, as long as the Player is alive.
fn get_username<'a>(conn: &ClientConnection<'a>) -> &'a str {
    conn.player.username.as_str()
}

fn main() {
    // The Player is created in the OUTER scope, so it lives longer.
    let player = Player::new(1, "alice");

    let username_copy: &str;

    {
        // Inner scope: the connection is created here and dropped at the
        // closing brace. It borrows `player`, which outlives it. This is valid.
        let mut conn = ClientConnection::new(&player, 42);
        conn.tick();
        conn.tick();

        println!(
            "Connection: player #{} ({}) in room {}, ticks: {}",
            conn.player.id, conn.player.username, conn.room_id, conn.ticks_connected
        );

        username_copy = get_username(&conn);
        println!("Username via get_username: {username_copy}");
    } // `conn` is dropped here; `player` is still alive.

    // Still valid: the returned &str is tied to `player`'s lifetime, not conn's.
    println!("After inner scope, username is still usable: {username_copy}");
    println!("Player #{} is still alive in outer scope.", player.id);

    // prevented by lifetime: uncomment lines below for error
    // let dangling_conn;
    // {
    //     let temp_player = Player::new(2, "bob");
    //     dangling_conn = ClientConnection::new(&temp_player, 7);
    // } // temp_player dropped here while dangling_conn still borrows it
    // println!("{}", dangling_conn.player.username);
    // error[E0597]: `temp_player` does not live long enough
}