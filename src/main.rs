use arboard::Clipboard;
use std::error::Error;
use std::ffi::OsStr;

fn slugify(text: &str) -> String {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}


fn title<I, S>(args: I) -> String
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
{
    let mut words: Vec<String> = vec![];
    for arg in args {
        let part = arg
            .as_ref()
            .to_string_lossy()
            .into_owned()
            .to_lowercase();

        words.push(slugify(&part))
    }
    words.join("-")
}

fn copy_to_clipboard(text: &str) -> Result<(), Box<dyn Error>> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text(text)?;
    Ok(())
}

fn main() {
    let result = title(std::env::args_os().skip(1));
    copy_to_clipboard(&result);
    println!("copied to clipboard: {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_name_already_lowered() {
        let args = &["foo"];
        assert_eq!("foo", title(args));
    }

    #[test]
    fn a_single_name_with_uppercase_letters() {
        let args = &["FoO"];
        assert_eq!("foo", title(args));
    }

    #[test]
    fn a_single_name_with_nonsense_chars() {
        let args = &["f!b(ar)f%oo[qux]lam&e"];
        assert_eq!("f-b-ar-f-oo-qux-lam-e", title(args));
    }

    #[test]
    fn a_single_name_with_nonsense_chars_vrepeated() {
        let args = &["foo!()%$%bar"];
        assert_eq!("foo-bar", title(args));
    }

    #[test]
    fn several_args() {
        let args = &["foo","bar","qux!!!law"];
        assert_eq!("foo-bar-qux-law", title(args));
    }

    #[test]
    fn single_letter_non_sense() {
        let args = &["!", "&"];
        assert_eq!("-", title(args));
    }

}
