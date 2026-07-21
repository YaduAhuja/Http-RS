mod server;
use server::start_server;

const MAX_HEADER_SIZE: u64 = 1 << 20;
const SERVER_PORT: u16 = 8080;

fn main() {
    start_server(SERVER_PORT, MAX_HEADER_SIZE);
}
