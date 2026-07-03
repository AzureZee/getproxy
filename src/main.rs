use std::io;
use windows_registry::CURRENT_USER;

fn main() -> io::Result<()> {
    let path = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Internet Settings";
    let key = CURRENT_USER.open(path)?;
    let proxy_enable = key.get_u32("ProxyEnable").map(|x| x == 1)?;
    let proxy_server = key.get_string("ProxyServer")?;
    println!("ProxyEnable {proxy_enable}\nProxyServer {proxy_server}");
    Ok(())
}
