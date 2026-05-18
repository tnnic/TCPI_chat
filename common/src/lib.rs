#[derive(Debug, Clone)]
pub struct Message {
    pub sender: String,
    pub text: String,
}

fn write_str(str: &str, out: &mut impl std::io::Write) -> std::io::Result<()> {
    let len_u32 = u32::try_from(str.len())
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    out.write_all(&len_u32.to_le_bytes())?;
    out.write_all(str.as_bytes())?;
    Ok(())
}

/// Записывает сообщение в поток вывода.
///
/// # Errors
///
/// Вернет ошибку [`std::io::Error`], если не удастся выполнить запись в поток `out`,
/// или если длина сообщения превысит максимально допустимый размер типа `u32`
pub fn write_message(msg: &Message, out: &mut impl std::io::Write) -> std::io::Result<()> {
    write_str(&msg.sender, out)?;
    write_str(&msg.text, out)?;
    Ok(())
}

// Читает строку из входящего потока данных.
fn read_str(from: &mut impl std::io::Read) -> std::io::Result<String> {
    let mut buf = [0u8; std::mem::size_of::<u32>()];
    from.read_exact(&mut buf)?;
    let len = u32::from_le_bytes(buf);

    let mut buf = vec![0u8; len as usize];
    from.read_exact(&mut buf)?;

    String::from_utf8(buf).map_err(|err| {
        eprintln!("Error decoding message from UTF-8: {err:?}");
        std::io::Error::new(std::io::ErrorKind::InvalidData, "UTF-8 decode error")
    })
}

/// Читает и десериализует объект сообщения из входящего потока данных.
///
/// # Errors
///
/// Вернет ошибку [`std::io::Error`], если возникли проблемы при чтении из потока `from`,
/// или если данные сообщения имеют некорректный формат.
pub fn read_message(from: &mut impl std::io::Read) -> std::io::Result<Message> {
    let sender = read_str(from)?;
    let text = read_str(from)?;
    Ok(Message { sender, text })
}
