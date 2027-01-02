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
        file: Rc::new(|| Box::pin(server_file())),
        connect: Rc::new(|url| connect(url).map_err(|e| e.to_string())),
    };
    Ok(own)
}

/// The text of `server.ron`, if there is one: beside the executable, or, in
/// a page, on its site.
async fn server_file() -> Result<Option<String>, String> {
    let exe = std::env::current_exe().ok();
    let beside = exe.as_deref().and_then(|exe| exe.parent());
    let folder = beside.map_or_else(|| SITE_FOLDER.to_owned(), |dir| dir.display().to_string());
    // The backend's reader of one text file beside the game, whatever the
    // file: from the disk on a desktop, fetched on the web.
    shuyi::app::read_voice_manifest(&folder, SERVER_FILE).await
}
