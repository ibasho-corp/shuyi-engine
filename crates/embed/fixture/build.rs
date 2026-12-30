//! Embeds `files/`, leaving its notes out, and `farm/` as `demo.cut` cuts it.

fn main() {
    shuyi_embed::Table::new("files")
        .skip("**/notes.txt")
        .write();
    shuyi_embed::Table::new("demo")
        .dir("farm")
        .cut("demo.cut")
        .write();
}
