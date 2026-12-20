// The site's search finds what a reader looks for (ticket 2893): over a
// built site's index, static/search.js must list the quick start first for
// "quick start", the problem code's page for "SH0001", and the input
// how-to page for "rebinding", each under its kind. Plain Node, no
// packages; CI's `site` job runs it over its build:
//
//     node site/tests/search.mjs <a built site>
//
// The index (`search_index.en.js`) and the engine that reads it
// (`elasticlunr.min.js`) are the built site's own, as Zola wrote them, and
// `find` is the function the menu's box calls.
import { createRequire } from "node:module";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);
const search = require(join(here, "..", "static", "search.js"));

const out = process.argv[2];
if (out === undefined) {
    console.error("search: name a built site: node site/tests/search.mjs <dir>");
    process.exit(2);
}
for (const name of ["search_index.en.js", "elasticlunr.min.js"]) {
    if (!existsSync(join(out, name))) {
        console.error("search: " + out + " has no " + name + ": is build_search_index on in site/config.toml?");
        process.exit(1);
    }
}

const elasticlunr = require(join(out, "elasticlunr.min.js"));
// The index is a script that sets `window.searchIndex`.
const page = {};
new Function("window", readFileSync(join(out, "search_index.en.js"), "utf8"))(page);
const index = elasticlunr.Index.load(page.searchIndex);

// The site's base is its home page's address, the shortest in the index.
const urls = Object.keys(page.searchIndex.documentStore.docs);
const base = urls.reduce((a, b) => (b.length < a.length ? b : a));

const failures = [];

// What a reader types, the page it must list, that page's kind, and
// whether the page must be the first.
const SEARCHES = [
    { query: "quick start", path: "learn/book/quick-start/", kind: "book", first: true },
    { query: "SH0001", path: "learn/errors/sh0001/", kind: "errors", first: false },
    { query: "rebinding", path: "learn/how-to/shuyi-input/", kind: "how-to", first: false }
];
for (const { query, path, kind, first } of SEARCHES) {
    const found = search.find(index, query, base);
    const listed = found.map((r) => r.url.slice(base.length)).join(", ") || "nothing";
    const at = found.findIndex((r) => r.url === base + path);
    if (at < 0) {
        failures.push(JSON.stringify(query) + " doesn't list " + path + " (it lists " + listed + ")");
    } else if (first && at !== 0) {
        failures.push(JSON.stringify(query) + " lists " + path + " at place " + (at + 1) + ", not first (it lists " + listed + ")");
    } else if (found[at].kind !== kind) {
        failures.push(JSON.stringify(query) + " lists " + path + " as " + found[at].kind + ", not " + kind);
    } else if (found[at].title === found[at].url) {
        failures.push(JSON.stringify(query) + " lists " + path + " with no title");
    }
}

// Every kind the box names has a page in the index, and a search never
// lists more than the box shows.
const kinds = new Set(urls.map((url) => search.kind(url, base)));
for (const kind of search.kinds) {
    if (!kinds.has(kind)) {
        failures.push("no page of the index is of the kind " + kind);
    }
}
if (search.find(index, "game", base).length !== search.most) {
    failures.push('"game" lists ' + search.find(index, "game", base).length + " pages, not the " + search.most + " the box shows");
}
// The best page of each kind is listed, however many pages of another
// kind say the word more often: "game" is in nearly every page, of every
// kind, and the list is still in the index's own order.
const everyKind = search.find(index, "game", base);
for (const kind of search.kinds) {
    if (!everyKind.some((r) => r.kind === kind)) {
        failures.push('"game" lists no page of the kind ' + kind);
    }
}
const order = index.search("game", { fields: { title: { boost: 3 }, body: { boost: 1 } }, bool: "AND", expand: true }).map((hit) => hit.ref);
const places = everyKind.map((r) => order.indexOf(r.url));
if (places.some((place, i) => place < 0 || (i > 0 && place < places[i - 1]))) {
    failures.push('"game" lists its pages out of the index\'s order (' + places.join(", ") + ")");
}
if (search.find(index, "zzqqxx", base).length !== 0) {
    failures.push('"zzqqxx", a word no page has, lists a page');
}

// `base.html` names every kind (`data-kind-<kind>`), and the other texts
// the script shows.
const home = readFileSync(join(out, "index.html"), "utf8");
const names = search.kinds.map((kind) => "data-kind-" + kind)
    .concat(["data-base", "data-engine", "data-index", "data-api", "data-api-text", "data-loading", "data-failed", "data-none"]);
for (const name of names) {
    if (!new RegExp("\\s" + name + '="[^"]+"').test(home)) {
        failures.push("the home page's search box has no " + name);
    }
}

if (failures.length > 0) {
    for (const f of failures) {
        console.error("search: " + f);
    }
    process.exit(1);
}
console.log("search: " + SEARCHES.length + " searches of " + urls.length + " pages list what they should");
