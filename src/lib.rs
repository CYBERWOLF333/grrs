use anyhow::{Context, Result};
use std::io::{BufRead, Write};

pub fn find_matches(reader: impl BufRead, pattern: &str, mut writer: impl Write) -> Result<()> {
    for line in reader.lines() {
        let line = line.context("could not read line")?;
        if line.contains(pattern) {
            writeln!(writer, "{}", line).context("could not write output")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_a_match() {
        let mut result = Vec::new();
        find_matches("lorem ipsum\ndolor sit amet".as_bytes(), "lorem", &mut result).unwrap();
        assert_eq!(result, b"lorem ipsum\n");
    }
}