//! Online play on this machine, for the window's binary: what the launch
//! says of the server, where its `server.ron` is, and the backend's
//! WebSocket. One code for a desktop and a page: a page has no command line
//! and no executable, and a desktop no page.

use std::rc::Rc;

use shuyi::net::{connect, page_is_secure, page_server};
use shuyi::prelude::{Bundle, ContentError};

use super::Host;
use super::address::named_by;
use crate::Own;

/// The file that names the server at run time, never packed into the game.
// check-text: not player text, a file name
const SERVER_FILE: &str = "server.ron";

/// Where a page finds it: the site's own `trails/` folder, from
/// `examples/trails/`, which the web build fills.
// check-text: not player text, a folder
const SITE_FOLDER: &str = "../../trails";

/// The game's own part ([`crate::own`]), its online play linked to this
/// machine.
pub fn own(bundle: &Bundle) -> Result<Own, Vec<ContentError>> {
    let mut own = crate::own(bundle)?;
    own.online.host = Host {
        launch: page_server().or_else(|| named_by(std::env::args().skip(1))),
        secure_page: page_is_secure(),
        file: Rc::new(|| Box::pin(server_file(folder()))),
        connect: Rc::new(|url| connect(url).map_err(|e| e.to_string())),
    };
    Ok(own)
}

/// Where `server.ron` is looked for: beside the executable, or, in a page,
/// on its site.
fn folder() -> String {
    let exe = std::env::current_exe().ok();
    let beside = exe.as_deref().and_then(|exe| exe.parent());
    beside.map_or_else(|| SITE_FOLDER.to_owned(), |dir| dir.display().to_string())
}

/// The text of the `server.ron` in `folder`, if there is one.
async fn server_file(folder: String) -> Result<Option<String>, String> {
    // The backend's reader of one text file beside the game, whatever the
    // file: from the disk on a desktop, fetched on the web.
    shuyi::app::read_voice_manifest(&folder, SERVER_FILE).await
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    /// What is read in `folder`, at once as on any desktop.
    fn read(folder: &Path) -> Result<Option<String>, String> {
        let file = pin!(server_file(folder.display().to_string()));
        match file.poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(read) => read,
            Poll::Pending => panic!("a desktop waits for its file"),
        }
    }

    #[test]
    fn a_server_file_is_read_as_it_is_and_none_is_no_error() {
        let name = format!("trails-server-file-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(read(&dir), Ok(None));
        let text = r#"(server: "wss://play.example.com/play")"#;
        fs::write(dir.join(SERVER_FILE), text).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(read(&dir), Ok(Some(text.to_owned())));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_desktop_looks_for_it_in_the_programs_own_folder() {
        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("{e}"));
        let name = exe.file_name().unwrap_or_else(|| panic!("no name"));
        assert!(Path::new(&folder()).join(name).is_file(), "{}", folder());
    }
}
