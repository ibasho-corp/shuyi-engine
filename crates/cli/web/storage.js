// Saves for the web build: a miniquad plugin over the browser's
// `localStorage`, and over IndexedDB for a game whose saves outgrow it. This
// file is Shuyi Engine's own code, written from MDN's Web Storage API pages
// (Window.localStorage and Storage: getItem, setItem, removeItem, key,
// length), its IndexedDB API pages (IDBFactory.open, IDBDatabase.transaction,
// IDBTransaction.commit, IDBObjectStore), its StorageManager pages (persist,
// estimate), and its TextEncoder and TextDecoder pages.
//
// The Rust side is crates/app/src/storage/web.rs, which declares exactly the
// `shuyi_storage_*` functions below (a test of shuyi-cli compares the two
// lists) and turns the numbers they return into its errors.
//
// Strings cross as UTF-8 bytes in the wasm memory. Rust passes a pointer and
// a length for each string it gives. For a string it asks for, it passes a
// buffer: the function writes the string there if it fits, and returns its
// length in bytes either way, so a length larger than the buffer means "ask
// again with a buffer this big" (nothing was written).
//
// `localStorage` can throw at every step: reading `window.localStorage` in a
// page whose storage is turned off (SecurityError), `setItem` when the quota
// is full (QuotaExceededError). Every function catches it and returns an
// error code, so the game warns and plays on.
//
// Where the saves are. A key is `<prefix><name>`, the prefix ending in "/".
// A game starts in `localStorage`, whose writes are synchronous. When a value
// is over LIMIT or `localStorage` is full, Rust asks for `shuyi_storage_move`,
// and every key of that prefix goes to IndexedDB, for good:
// - `cache` holds the database's entries. The page fills it before the game
//   starts (`shuyi_storage_ready`), so the game's reads stay synchronous.
// - A write changes the cache and starts a transaction in the same call. While
//   one runs, later writes wait and go together in the next, so the database
//   always holds the saves as they were at one moment. As the page hides or
//   closes, what waits starts at once.
// - The move is one transaction, with a marker (`<prefix>.moved`, which is no
//   key a game may write). Only once it is on disk do the old keys leave
//   `localStorage`, where the same marker then says where the saves went.
(function () {
    "use strict";

    // Keep equal to PLUGIN_VERSION in crates/app/src/storage/web.rs.
    var VERSION = 2;

    // The error codes, kept equal to the ones in
    // crates/app/src/storage/local_storage.rs.
    // No value under the key (get), or no key at the index (key).
    var ABSENT = -1;
    // The page may not use its storage: turned off, or a sandboxed frame.
    var BLOCKED = -2;
    // The storage is full.
    var FULL = -3;
    // The browser threw something else.
    var FAILED = -4;
    // The value is over LIMIT: move the saves to IndexedDB, then ask again.
    var LARGE = -5;
    // The saves are in IndexedDB, and this page didn't read them: it couldn't
    // open it, or another tab moved them since.
    var ELSEWHERE = -6;

    // The largest value kept in `localStorage`, in bytes.
    var LIMIT = 1024 * 1024;
    // How long the game's start waits for IndexedDB, in milliseconds.
    var PATIENCE = 5000;

    var DATABASE = "shuyi-saves";
    var STORE = "saves";
    // The marker's name after a game's prefix. Kept equal to MARKER in
    // crates/app/src/storage/local_storage.rs.
    var MARKER = ".moved";
    // The `localStorage` key that says the browser was asked to keep the
    // storage: one for the site, as the browser's answer is.
    var ASKED = "shuyi.asked-to-keep";

    var encoder = new TextEncoder();
    var decoder = new TextDecoder("utf-8");

    // The open database, or null.
    var db = null;
    // The database's entries by key, or null until they are read.
    var cache = null;
    // The keys whose value in the cache isn't in a transaction yet.
    var dirty = new Set();
    // The transactions running.
    var writing = 0;
    // Why the last transaction failed: the next write answers it.
    var failed = 0;
    // The keys `shuyi_storage_len` counted.
    var listed = [];
    // Whether the game wants the browser asked to keep its storage.
    var wants_keeping = false;
    // `navigator.storage.estimate()`'s answer, in bytes; -1 is unknown.
    var used = -1;
    var quota = -1;

    // The page's `localStorage`. Throws if the page may not use it.
    function store() {
        var storage = window.localStorage;
        if (storage === null || storage === undefined) {
            throw { name: "SecurityError" };
        }
        return storage;
    }

    // The error code for an exception the browser's storage threw.
    function code_of(error) {
        var name = error && error.name;
        // Firefox named its quota error NS_ERROR_DOM_QUOTA_REACHED once.
        if (name === "QuotaExceededError" || name === "NS_ERROR_DOM_QUOTA_REACHED") {
            return FULL;
        }
        if (name === "SecurityError") {
            return BLOCKED;
        }
        return name === "Elsewhere" ? ELSEWHERE : FAILED;
    }

    // The string of `length` bytes of UTF-8 at `pointer`.
    function text_at(pointer, length) {
        return decoder.decode(new Uint8Array(wasm_memory.buffer, pointer, length));
    }

    // Writes `text` as UTF-8 into the `capacity` bytes at `pointer` if it
    // fits; returns its length in bytes either way.
    function give(text, pointer, capacity) {
        var bytes = encoder.encode(text);
        if (bytes.length <= capacity) {
            new Uint8Array(wasm_memory.buffer, pointer, bytes.length).set(bytes);
        }
        return bytes.length;
    }

    function prefix_of(key) {
        return key.slice(0, key.lastIndexOf("/") + 1);
    }

    // Whether the saves of `prefix` are in the database.
    function moved(prefix) {
        return cache !== null && cache.has(prefix + MARKER);
    }

    // Whether `key` is kept in the database. Throws when it is and this page
    // can't read it, so a game never takes its saves for gone.
    function in_database(key) {
        var prefix = prefix_of(key);
        if (moved(prefix)) {
            return true;
        }
        if (store().getItem(prefix + MARKER) !== null) {
            throw { name: "Elsewhere" };
        }
        return false;
    }

    // Every key of `localStorage`.
    function local_keys() {
        var keys = [];
        for (var index = 0; index < store().length; index++) {
            keys.push(store().key(index));
        }
        return keys;
    }

    // Clears `localStorage` of what `prefix` had there, now that the database
    // holds it, and leaves the marker.
    function settle(prefix) {
        try {
            local_keys().forEach(function (key) {
                if (key.startsWith(prefix)) {
                    store().removeItem(key);
                }
            });
            store().setItem(prefix + MARKER, "1");
        } catch (error) {
            console.warn("storage: localStorage couldn't be cleared after the move: " + error);
        }
    }

    // Opens the database, then calls `then` with null, or with why not.
    function connect(then) {
        try {
            var request = window.indexedDB.open(DATABASE, 1);
            request.onupgradeneeded = function () {
                request.result.createObjectStore(STORE);
            };
            request.onsuccess = function () {
                db = request.result;
                // The browser may close it on its own; the next write opens
                // it again.
                db.onclose = function () {
                    db = null;
                };
                db.onversionchange = function () {
                    db.close();
                    db = null;
                };
                then(null);
            };
            request.onerror = function () {
                then(request.error);
            };
        } catch (error) {
            then(error);
        }
    }

    function write_failed(error) {
        failed = code_of(error);
        console.error("storage: IndexedDB didn't take a save: " + error);
    }

    // Writes what waits, in one transaction started before it returns. What a
    // failed one held waits again, for the next write.
    function begin() {
        if (dirty.size === 0) {
            return;
        }
        if (db === null) {
            writing += 1;
            connect(function (error) {
                writing -= 1;
                if (error) {
                    write_failed(error);
                } else {
                    begin();
                }
            });
            return;
        }
        var batch = Array.from(dirty);
        var transaction;
        try {
            transaction = db.transaction(STORE, "readwrite");
        } catch (error) {
            // The connection is closing: the next write opens another.
            db = null;
            write_failed(error);
            return;
        }
        dirty.clear();
        writing += 1;
        transaction.oncomplete = function () {
            writing -= 1;
            failed = 0;
            batch.forEach(function (key) {
                var prefix = prefix_of(key);
                if (key === prefix + MARKER) {
                    settle(prefix);
                }
            });
            if (writing === 0) {
                begin();
            }
        };
        transaction.onabort = function () {
            writing -= 1;
            batch.forEach(function (key) {
                dirty.add(key);
            });
            write_failed(transaction.error);
        };
        try {
            var saves = transaction.objectStore(STORE);
            batch.forEach(function (key) {
                if (cache.has(key)) {
                    saves.put(cache.get(key), key);
                } else {
                    saves.delete(key);
                }
            });
            if (transaction.commit) {
                transaction.commit();
            }
        } catch (error) {
            console.error("storage: " + error);
            transaction.abort();
        }
    }

    // Marks `key` as changed in the cache and writes it, unless a transaction
    // runs, whose end writes it. Answers the last failure, if the database
    // hasn't taken a write since.
    function changed(key) {
        dirty.add(key);
        // The marker with it, in case the player cleared the site's data
        // under the open page: saves without it would never be read.
        dirty.add(prefix_of(key) + MARKER);
        if (writing === 0) {
            begin();
        }
        return failed;
    }

    window.addEventListener("pagehide", begin);
    document.addEventListener("visibilitychange", function () {
        if (document.visibilityState === "hidden") {
            begin();
        }
    });

    // Fills the cache from the database, then calls `then`.
    function read_database(then) {
        // The markers from before the database is read: one that it doesn't
        // have was left by a database the browser has cleared since.
        var markers = [];
        try {
            markers = local_keys().filter(function (key) {
                return key === prefix_of(key) + MARKER;
            });
        } catch (error) {
            // No `localStorage`: each call will say so.
        }
        function give_up(error) {
            console.warn("storage: IndexedDB can't be read: " + error);
            then();
        }
        connect(function (error) {
            if (error) {
                give_up(error);
                return;
            }
            try {
                var saves = db.transaction(STORE, "readonly").objectStore(STORE);
                var keys = saves.getAllKeys();
                var values = saves.getAll();
                values.onsuccess = function () {
                    cache = new Map();
                    keys.result.forEach(function (key, index) {
                        cache.set(key, values.result[index]);
                    });
                    markers.forEach(function (marker) {
                        if (!cache.has(marker)) {
                            store().removeItem(marker);
                        }
                    });
                    // A page closed between the move and its clearing.
                    cache.forEach(function (_, key) {
                        if (key === prefix_of(key) + MARKER) {
                            settle(prefix_of(key));
                        }
                    });
                    then();
                };
                values.onerror = function () {
                    give_up(values.error);
                };
            } catch (thrown) {
                give_up(thrown);
            }
        });
    }

    // Asks how much the site's storage holds and may hold, then calls `then`.
    function read_estimate(then) {
        var manager = navigator.storage;
        if (!manager || !manager.estimate) {
            then();
            return;
        }
        manager.estimate().then(function (answer) {
            used = answer.usage === undefined ? -1 : answer.usage;
            quota = answer.quota === undefined ? -1 : answer.quota;
        }).catch(function (error) {
            console.warn("storage: the browser didn't say how full it is: " + error);
        }).then(then).catch(function (error) {
            // `then` may start the game. An error thrown in a promise isn't
            // the page's `error` event, so it is given to `console.error`,
            // where shell.js hears it and shows it.
            console.error("storage: the game didn't start:", error);
        });
    }

    // Both reads start as the page loads this file; `waiting` is the game's
    // start, once the page gives it.
    var reads = 2;
    var waiting = null;
    function start_if_ready() {
        if (reads === 0 && waiting !== null) {
            var start = waiting;
            waiting = null;
            start();
        }
    }
    function one_read() {
        reads -= 1;
        start_if_ready();
    }
    read_database(one_read);
    read_estimate(one_read);

    // Calls `start` once the saves in IndexedDB are read, or after PATIENCE:
    // a browser that never answers doesn't stop the game.
    window.shuyi_storage_ready = function (start) {
        waiting = start;
        setTimeout(function () {
            if (reads > 0 && waiting !== null) {
                console.warn("storage: IndexedDB didn't answer in time; the game starts without it");
                reads = 0;
                start_if_ready();
            }
        }, PATIENCE);
        start_if_ready();
    };

    // Asks the browser, once for the site, never to clear its storage under
    // pressure. Firefox asks the player, so the question isn't repeated.
    function ask_to_keep() {
        if (!wants_keeping) {
            return;
        }
        try {
            var before = store().getItem(ASKED);
            if (before === null) {
                // Written first: where it can't be, the next write tries.
                store().setItem(ASKED, "asked");
            }
        } catch (error) {
            return;
        }
        wants_keeping = false;
        if (before !== null) {
            console.info("storage: not asked again to keep the saves (" + before + ")");
            return;
        }
        function answered(answer) {
            console.info("storage: asked the browser to keep the saves: " + answer);
            try {
                store().setItem(ASKED, answer);
            } catch (error) {
                // It stays "asked".
            }
        }
        var manager = navigator.storage;
        if (!manager || !manager.persist) {
            answered("not asked, it can't");
            return;
        }
        manager.persist().then(function (granted) {
            answered(granted ? "granted" : "refused");
        }).catch(function (error) {
            answered("failed, " + error);
        });
    }

    function register_plugin(importObject) {
        // The value under the key, given into the buffer; ABSENT if none.
        importObject.env.shuyi_storage_get = function (key, key_length, buffer, capacity) {
            try {
                var name = text_at(key, key_length);
                var value = in_database(name) ? cache.get(name) : store().getItem(name);
                return value === null || value === undefined ? ABSENT : give(value, buffer, capacity);
            } catch (error) {
                return code_of(error);
            }
        };
        // Stores the value under the key; 0 once it is stored (in the
        // database: once its transaction has started). LARGE asks for the
        // move first.
        importObject.env.shuyi_storage_set = function (key, key_length, value, value_length) {
            try {
                var name = text_at(key, key_length);
                var code = 0;
                if (in_database(name)) {
                    cache.set(name, text_at(value, value_length));
                    code = changed(name);
                } else if (value_length > LIMIT && cache !== null) {
                    return LARGE;
                } else {
                    store().setItem(name, text_at(value, value_length));
                }
                ask_to_keep();
                return code;
            } catch (error) {
                return code_of(error);
            }
        };
        // Removes the key, if it is there; 0 once it is gone.
        importObject.env.shuyi_storage_remove = function (key, key_length) {
            try {
                var name = text_at(key, key_length);
                if (in_database(name)) {
                    return cache.delete(name) ? changed(name) : 0;
                }
                store().removeItem(name);
                return 0;
            } catch (error) {
                return code_of(error);
            }
        };
        // Moves the saves with the key's prefix to the database, written with
        // the next `set`; 0 once they are in the cache, FULL without a
        // database.
        importObject.env.shuyi_storage_move = function (key, key_length) {
            try {
                var prefix = prefix_of(text_at(key, key_length));
                if (cache === null) {
                    return FULL;
                }
                if (moved(prefix)) {
                    return 0;
                }
                local_keys().forEach(function (name) {
                    if (name.startsWith(prefix)) {
                        cache.set(name, store().getItem(name));
                        dirty.add(name);
                    }
                });
                cache.set(prefix + MARKER, "1");
                dirty.add(prefix + MARKER);
                console.info("storage: the saves of " + prefix + " move to IndexedDB");
                return 0;
            } catch (error) {
                return code_of(error);
            }
        };
        // How many keys the page's storage holds: those of every page of its
        // origin, other games' too. A marker among them is one whose saves
        // this page couldn't read.
        importObject.env.shuyi_storage_len = function () {
            try {
                listed = local_keys().filter(function (key) {
                    return !moved(prefix_of(key));
                });
                if (cache !== null) {
                    cache.forEach(function (_, key) {
                        if (key !== prefix_of(key) + MARKER) {
                            listed.push(key);
                        }
                    });
                }
                return listed.length;
            } catch (error) {
                return code_of(error);
            }
        };
        // The key at `index` of those `len` counted last, given into the
        // buffer; ABSENT past the end.
        importObject.env.shuyi_storage_key = function (index, buffer, capacity) {
            return index < listed.length ? give(listed[index], buffer, capacity) : ABSENT;
        };
        // From now on the first write asks the browser to keep the storage.
        importObject.env.shuyi_storage_keep = function () {
            wants_keeping = true;
        };
        // How many bytes the site's storage held as the page loaded, and how
        // many it may hold; -1 where the browser doesn't say.
        importObject.env.shuyi_storage_used = function () {
            return used;
        };
        importObject.env.shuyi_storage_quota = function () {
            return quota;
        };
    }

    miniquad_add_plugin({
        register_plugin: register_plugin,
        name: "shuyi_storage",
        version: VERSION
    });
})();
