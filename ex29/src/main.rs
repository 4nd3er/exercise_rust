use std::{
    hash::{DefaultHasher, Hash, Hasher}, io::{Read, Write}, net::{TcpListener, TcpStream}
};

const ADDR: &str = "0.0.0.0:1234";

fn handle_client(users: &mut Vec<u64>, mut stream: TcpStream) -> std::io::Result<()> {
    let mut buffer = [0; 1024];
    let mut hasher = DefaultHasher::new();

    let bytes_read = stream.read(&mut buffer)?;

    let request = String::from_utf8_lossy(&buffer[..bytes_read]);
    request.hash(&mut hasher);
    println!("{}", request);

    let id = hasher.finish();

    if !users.contains(&id) {
        users.push(id);
    }

    // Obtener el método HTTP
    let method = request.split_whitespace().next().unwrap_or("");

    println!("Método recibido: {}", method);

    let message = match method {
        "GET" => format!("Petición GET recibida {} {:?}\n Usuarios: {:?}", "bienvenido user: ", id, users),
        "POST" => format!("Petición POST recibida {} {:?}\n Usuarios: {:?}", "bienvenido user: ", id, users),
        "PUT" => format!("Petición PUT recibida {} {:?}\n Usuarios: {:?}", "bienvenido user: ", id, users),
        "DELETE" => format!("Petición DELETE recibida {} {:?}\n Usuarios: {:?}", "bienvenido user: ", id, users),
        _ => "Método no soportado".to_string(),
    };

    // Crear respuesta HTTP
    let response = format!(
        "HTTP/1.1 200 OK\r\n\
        Content-Type: text/plain\r\n\
        Content-Length: {}\r\n\
        Connection: close\r\n\
        \r\n\
        {}",
        message.len(),
        message
    );

    stream.write_all(response.as_bytes())?;

    Ok(())
}

fn listener() -> std::io::Result<()> {
    let listener = TcpListener::bind(ADDR)?;
    let mut users: Vec<u64> = vec![];
    
    let streams = listener.incoming();

    for stream in streams {
        handle_client(&mut users, stream?)?;
    }

    Ok(())
}

fn main() {
    listener().unwrap();
}
