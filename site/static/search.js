// The site's search (ticket 2893): the box in the menu, over Learn (the
// book, the problem codes, the how-to pages) and the site's other pages.
//
// - Zola writes the index, `search_index.en.js`, and the engine that reads
//   it, `elasticlunr.min.js`, into the build's root (`config.toml`,
//   `build_search_index`). Neither is loaded with a page: the box loads
//   both the first time it is focused.
// - `base.html` holds the box (`form#site-search`), hidden, and every text
//   this file shows, as the form's `data-*`; this file holds no text. It
//   unhides the box, so with no JavaScript there is none.
// - The results are a list under the box: each page's kind (`KINDS`) and
//   title, the best `MOST`, then a link that searches the API docs for the
//   same words. Down and Up move through them, Enter opens the marked one
//   (the first, when none is marked), and Escape shuts the list. The focus
//   stays in the box: the marked result is its `aria-activedescendant`.
//
// `find` and `kind` are also what `tests/search.mjs` runs over a built
// site's index, in Node.
(function (root) {
  "use strict";

  // A page's kind, by the start of its path under the site's base; the
  // first that fits. `base.html` names each (`data-kind-<kind>`).
  const KINDS = [
    ["learn/book/", "book"],
    ["learn/errors/", "errors"],
    ["learn/how-to/", "how-to"],
    ["news/", "news"]
  ];
  const OTHER = "site";
  // How many results the list shows.
  const MOST = 8;
  // Every word must be in a page, a word in its title counts for more, and
  // a word's start finds the longer word.
  const HOW = { fields: { title: { boost: 3 }, body: { boost: 1 } }, bool: "AND", expand: true };

  function kind(url, base) {
    const path = url.startsWith(base) ? url.slice(base.length) : url;
    for (const [start, name] of KINDS) {
      if (path.startsWith(start)) {
        return name;
      }
    }
    return OTHER;
  }

  // The best `MOST` pages for `query` in `index` (elasticlunr's, loaded),
  // best first: each page's `url`, `title` and `kind`. The best page of
  // each kind is always among them: where the best `MOST` leave a kind
  // out, its best page takes the place of the last page of a kind listed
  // more than once. So a reader after the how-to finds it under a row of
  // chapters that say the word more often.
  function find(index, query, base) {
    const hits = index.search(query, HOW).map(function (hit, place) {
      const doc = index.documentStore.getDoc(hit.ref);
      return { url: hit.ref, title: (doc && doc.title) || hit.ref, kind: kind(hit.ref, base), place: place };
    });
    const shown = hits.slice(0, MOST);
    for (const hit of hits.slice(MOST)) {
      if (shown.some((page) => page.kind === hit.kind)) {
        continue;
      }
      for (let i = shown.length - 1; i >= 0; i--) {
        if (shown.filter((page) => page.kind === shown[i].kind).length > 1) {
          shown.splice(i, 1);
          shown.push(hit);
          break;
        }
      }
    }
    return shown.sort((a, b) => a.place - b.place).map(function (page) {
      return { url: page.url, title: page.title, kind: page.kind };
    });
  }

  const api = { find: find, kind: kind, kinds: KINDS.map((k) => k[1]).concat(OTHER), most: MOST };
  if (typeof module === "object" && module.exports) {
    module.exports = api;
    return;
  }
  root.shuyiSearch = api;

  const document = root.document;

  function script(src) {
    return new Promise(function (resolve, reject) {
      const tag = document.createElement("script");
      tag.src = src;
      tag.onload = resolve;
      tag.onerror = reject;
      document.head.appendChild(tag);
    });
  }

  function start() {
    const form = document.getElementById("site-search");
    if (form === null) {
      return;
    }
    const box = form.querySelector("input");
    const panel = form.querySelector(".search-panel");
    const list = form.querySelector("[role=listbox]");
    const status = form.querySelector("[role=status]");
    const text = form.dataset;
    // Zola writes a folder's address with or without its last `/`.
    const base = text.base.replace(/\/*$/, "/");
    const apiDocs = text.api.replace(/\/*$/, "/");

    // "none" until the box is first focused, then "loading", then "ready"
    // or "failed".
    let state = "none";
    let index = null;
    // The marked result's place in the list, or -1.
    let marked = -1;

    function load() {
      if (state !== "none") {
        return;
      }
      state = "loading";
      script(text.engine)
        .then(function () {
          return script(text.index);
        })
        .then(function () {
          index = root.elasticlunr.Index.load(root.searchIndex);
          state = "ready";
        })
        .catch(function () {
          state = "failed";
        })
        .then(show);
    }

    function options() {
      return Array.from(list.children);
    }

    function mark(place) {
      const all = options();
      marked = place;
      all.forEach(function (option, i) {
        option.setAttribute("aria-selected", i === place ? "true" : "false");
      });
      if (place >= 0) {
        box.setAttribute("aria-activedescendant", all[place].id);
        all[place].scrollIntoView({ block: "nearest" });
      } else {
        box.removeAttribute("aria-activedescendant");
      }
    }

    function shut() {
      panel.hidden = true;
      box.setAttribute("aria-expanded", "false");
      mark(-1);
    }

    function option(href, label, title) {
      const a = document.createElement("a");
      a.setAttribute("role", "option");
      a.id = "site-search-option-" + list.children.length;
      a.href = href;
      if (label !== null) {
        const tag = document.createElement("span");
        tag.className = "search-kind";
        tag.textContent = label;
        a.appendChild(tag);
      }
      const name = document.createElement("span");
      name.textContent = title;
      a.appendChild(name);
      list.appendChild(a);
    }

    // Draws the list for the box's words: the pages found, then the link
    // to the API docs' own search, which is there whatever the index does.
    function show() {
      const query = box.value.trim();
      list.replaceChildren();
      marked = -1;
      box.removeAttribute("aria-activedescendant");
      if (query === "") {
        shut();
        return;
      }
      let found = [];
      if (state === "ready") {
        found = find(index, query, base);
      }
      for (const page of found) {
        option(page.url, text["kind" + page.kind.replace(/(^|-)(.)/g, (all, dash, c) => c.toUpperCase())], page.title);
      }
      option(apiDocs + "?search=" + encodeURIComponent(query), null, text.apiText.replace("%s", query));
      if (state === "ready") {
        status.textContent = found.length === 0 ? text.none : "";
      } else {
        status.textContent = state === "failed" ? text.failed : text.loading;
      }
      status.hidden = status.textContent === "";
      panel.hidden = false;
      box.setAttribute("aria-expanded", "true");
    }

    box.addEventListener("focus", function () {
      load();
      show();
    });
    box.addEventListener("input", show);
    box.addEventListener("keydown", function (event) {
      const count = list.children.length;
      if (event.key === "Escape") {
        if (!panel.hidden) {
          event.preventDefault();
          shut();
        }
      } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        if (panel.hidden) {
          show();
        } else if (count > 0) {
          const step = event.key === "ArrowDown" ? 1 : -1;
          mark(marked < 0 ? (step > 0 ? 0 : count - 1) : (marked + step + count) % count);
        }
        event.preventDefault();
      }
    });
    form.addEventListener("submit", function (event) {
      event.preventDefault();
      if (panel.hidden) {
        show();
      }
      const all = options();
      if (all.length > 0) {
        root.location.assign(all[Math.max(marked, 0)].href);
      }
    });
    // A press on a result must not take the focus, and with it the list,
    // before its click.
    panel.addEventListener("mousedown", function (event) {
      event.preventDefault();
    });
    form.addEventListener("focusout", function (event) {
      if (!form.contains(event.relatedTarget)) {
        shut();
      }
    });

    form.hidden = false;
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})(this);
