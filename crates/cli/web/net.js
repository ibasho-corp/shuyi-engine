// WebSockets for the web build: a miniquad plugin over the browser's
// `WebSocket`, which a page can dial out on (it can't listen). This file is
// Shuyi Engine's own code, written from MDN's WebSocket API pages
// (WebSocket: the constructor, binaryType, bufferedAmount, readyState, send,
// close, and the open, message, error and close events, with CloseEvent's
// code and reason), its TextEncoder and TextDecoder pages, and its
// Location.search and Location.protocol pages.
//
// The Rust side is crates/app/src/web_socket.rs, which declares exactly the
// `shuyi_net_*` functions below (a test of shuyi-cli compares the two
// lists). The live link's page dials out on it (ticket 2522), and a game's
// online play (`shuyi_app::net::WsClient`, ticket 1142).
//
// Strings and bytes cross at a pointer and a length in the wasm memory,
// never as `sapp_jsutils.js`'s objects. Received messages, text and binary,
// wait in each socket's one queue until Rust takes them, a frame at a time;
// past MAX_QUEUED bytes waiting, of both kinds together, the socket is
// closed and its queue dropped.
(function () {
    "use strict";

    // Keep equal to PLUGIN_VERSION in crates/app/src/web_socket.rs.
    var VERSION = 3;

    // The most bytes of received messages waiting in one socket's queue,
    // text and binary counted together.
    var MAX_QUEUED = 64 * 1024 * 1024;

    // What each message waiting costs against MAX_QUEUED beside its bytes,
    // so empty messages can't pile up for nothing (as the native client
    // counts them).
    var MESSAGE_COST = 64;

    // The states Rust reads (`shuyi_net_state`).
    var CONNECTING = 0;
    var OPEN = 1;
    var CLOSED = 2;

    // The kinds of a received message (`shuyi_net_next_kind`).
    var TEXT = 0;
    var BINARY = 1;

    // The close code `shuyi_net_close_code` reads while the socket hasn't
    // closed, and the one it reads when it closed before it ever opened (a
    // refused connect: the browser says no more than that).
    var NOT_CLOSED = -1;
    var NEVER_OPENED = 0;

    // The close code and reason of a socket closed here because its queue
    // went over MAX_QUEUED: 1009 is "message too big".
    var OVERFLOW_CODE = 1009;
    var OVERFLOW_REASON = "over " + MAX_QUEUED + " bytes of messages waiting";

    var encoder = new TextEncoder();
    var decoder = new TextDecoder("utf-8");

    // The open sockets by id: { ws, queue: [{ bytes, kind }], queued,
    // dropped, opened, code, reason }.
    var sockets = {};
    var next_id = 1;

    // The string of `length` bytes of UTF-8 at `pointer`.
    function text_at(pointer, length) {
        return decoder.decode(new Uint8Array(wasm_memory.buffer, pointer, length));
    }

    // Writes `bytes` into the `capacity` bytes at `pointer` if they fit;
    // returns their length either way.
    function give(bytes, pointer, capacity) {
        if (bytes.length <= capacity) {
            new Uint8Array(wasm_memory.buffer, pointer, bytes.length).set(bytes);
        }
        return bytes.length;
    }

    // The page's `location.hash` as UTF-8.
    function hash() {
        return encoder.encode(window.location.hash);
    }

    // The page's `location.search` (its query, `?` and all) as UTF-8.
    function query() {
        return encoder.encode(window.location.search);
    }

    // Puts a received message in the socket's queue, or, past MAX_QUEUED
    // bytes waiting, drops the queue and closes the socket. Every message,
    // text or binary, goes through here, so both count against the one cap.
    function enqueue(socket, bytes, kind) {
        if (socket.dropped) {
            return;
        }
        var cost = bytes.length + MESSAGE_COST;
        if (socket.queued + cost > MAX_QUEUED) {
            console.warn("shuyi_net: " + OVERFLOW_REASON + ", so the socket is closed");
            socket.dropped = true;
            socket.queue = [];
            socket.queued = 0;
            socket.code = OVERFLOW_CODE;
            socket.reason = OVERFLOW_REASON;
            socket.ws.close();
            return;
        }
        socket.queue.push({ bytes: bytes, kind: kind });
        socket.queued += cost;
    }

    // The socket of `id` that is open for sending, or undefined.
    function sendable(id) {
        var socket = sockets[id];
        if (socket === undefined || socket.dropped || socket.ws.readyState !== WebSocket.OPEN) {
            return undefined;
        }
        return socket;
    }

    function register_plugin(importObject) {
        // Opens a socket to the URL; returns its id, or -1 where the
        // browser refuses the URL (a syntax error, a blocked port).
        importObject.env.shuyi_net_open = function (url, url_length) {
            var ws;
            try {
                ws = new WebSocket(text_at(url, url_length));
            } catch (error) {
                console.warn("shuyi_net: " + error);
                return -1;
            }
            ws.binaryType = "arraybuffer";
            var id = next_id++;
            var socket = {
                ws: ws,
                queue: [],
                queued: 0,
                dropped: false,
                opened: false,
                code: NOT_CLOSED,
                reason: ""
            };
            ws.onopen = function () {
                socket.opened = true;
            };
            ws.onmessage = function (event) {
                if (typeof event.data === "string") {
                    enqueue(socket, encoder.encode(event.data), TEXT);
                } else if (event.data instanceof ArrayBuffer) {
                    enqueue(socket, new Uint8Array(event.data), BINARY);
                }
            };
            // An error is followed by a close event, which keeps the code;
            // before the socket opened, it reads as a refused connect.
            ws.onclose = function (event) {
                if (socket.code !== NOT_CLOSED) {
                    return;
                }
                if (socket.opened) {
                    socket.code = event.code;
                    socket.reason = event.reason;
                } else {
                    socket.code = NEVER_OPENED;
                }
            };
            sockets[id] = socket;
            return id;
        };
        // CONNECTING, OPEN or CLOSED (closing counts as closed); CLOSED for
        // an id that isn't open.
        importObject.env.shuyi_net_state = function (id) {
            var socket = sockets[id];
            if (socket === undefined || socket.dropped) {
                return CLOSED;
            }
            var state = socket.ws.readyState;
            if (state === WebSocket.CONNECTING) {
                return CONNECTING;
            }
            return state === WebSocket.OPEN ? OPEN : CLOSED;
        };
        // Sends the text as one text message; 0 once it is handed to the
        // browser, -1 when the socket isn't open.
        importObject.env.shuyi_net_send = function (id, text, text_length) {
            var socket = sendable(id);
            if (socket === undefined) {
                return -1;
            }
            try {
                socket.ws.send(text_at(text, text_length));
                return 0;
            } catch (error) {
                return -1;
            }
        };
        // Sends the bytes as one binary message, a copy of them; 0 once it
        // is handed to the browser, -1 when the socket isn't open.
        importObject.env.shuyi_net_send_bytes = function (id, bytes, length) {
            var socket = sendable(id);
            if (socket === undefined) {
                return -1;
            }
            try {
                socket.ws.send(new Uint8Array(wasm_memory.buffer, bytes, length).slice());
                return 0;
            } catch (error) {
                return -1;
            }
        };
        // The bytes sent and not yet handed to the network
        // (`bufferedAmount`); 0 for an id that isn't open.
        importObject.env.shuyi_net_buffered = function (id) {
            var socket = sockets[id];
            if (socket === undefined) {
                return 0;
            }
            return Math.min(socket.ws.bufferedAmount, 0x7fffffff);
        };
        // The next received message's length in bytes, or -1 when none
        // waits.
        importObject.env.shuyi_net_next_len = function (id) {
            var socket = sockets[id];
            if (socket === undefined || socket.queue.length === 0) {
                return -1;
            }
            return socket.queue[0].bytes.length;
        };
        // The next received message's kind: TEXT or BINARY, or -1 when none
        // waits.
        importObject.env.shuyi_net_next_kind = function (id) {
            var socket = sockets[id];
            if (socket === undefined || socket.queue.length === 0) {
                return -1;
            }
            return socket.queue[0].kind;
        };
        // Copies the next message into the buffer and drops it from the
        // queue; returns its length, or -1 when none waits or it doesn't
        // fit (then it stays).
        importObject.env.shuyi_net_take = function (id, buffer, capacity) {
            var socket = sockets[id];
            if (socket === undefined || socket.queue.length === 0) {
                return -1;
            }
            var bytes = socket.queue[0].bytes;
            if (bytes.length > capacity) {
                return -1;
            }
            give(bytes, buffer, capacity);
            socket.queue.shift();
            socket.queued -= bytes.length + MESSAGE_COST;
            return bytes.length;
        };
        // How the socket closed: NOT_CLOSED while it hasn't (or for an id
        // that isn't open), NEVER_OPENED when it closed before it opened,
        // else the close event's code (1000 normal, 1006 lost, ...).
        importObject.env.shuyi_net_close_code = function (id) {
            var socket = sockets[id];
            return socket === undefined ? NOT_CLOSED : socket.code;
        };
        // Writes the close event's reason, as UTF-8, into the buffer if it
        // fits; returns its length either way (0 with none).
        importObject.env.shuyi_net_close_reason = function (id, buffer, capacity) {
            var socket = sockets[id];
            if (socket === undefined) {
                return 0;
            }
            return give(encoder.encode(socket.reason), buffer, capacity);
        };
        // Closes the socket and forgets it.
        importObject.env.shuyi_net_close = function (id) {
            var socket = sockets[id];
            if (socket !== undefined) {
                delete sockets[id];
                socket.ws.close();
            }
        };
        // The length in bytes of the page's `location.hash`, as UTF-8.
        importObject.env.shuyi_net_hash_len = function () {
            return hash().length;
        };
        // Writes the page's `location.hash` into the buffer if it fits;
        // returns its length either way.
        importObject.env.shuyi_net_hash = function (buffer, capacity) {
            return give(hash(), buffer, capacity);
        };
        // The length in bytes of the page's `location.search`, as UTF-8.
        importObject.env.shuyi_net_query_len = function () {
            return query().length;
        };
        // Writes the page's `location.search` into the buffer if it fits;
        // returns its length either way.
        importObject.env.shuyi_net_query = function (buffer, capacity) {
            return give(query(), buffer, capacity);
        };
        // 1 when the page was served over `https://`, else 0.
        importObject.env.shuyi_net_page_secure = function () {
            return window.location.protocol === "https:" ? 1 : 0;
        };
    }

    miniquad_add_plugin({
        register_plugin: register_plugin,
        name: "shuyi_net",
        version: VERSION
    });
})();
