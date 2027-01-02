// Sound output for the web build: a miniquad plugin over the browser's Web Audio.
// This file is Shuyi Engine's own code, written from the W3C Web Audio specification
// and MDN, unlike the vendored plugins next to it.
//
// The Rust side is crates/sound-out/src/sys.rs, which declares exactly the
// `shuyi_sound_*` functions below (a test of shuyi-cli compares the two lists), and
// crates/sound-out/src/web.rs, which says the same contract from there:
//
// - Rust's `shuyi_sound_fill(frames)` mixes that many frames and returns where they
//   are, 16-bit stereo, interleaved. They are good until the next call, so they are
//   copied at once.
// - They go to an AudioWorklet in a transferred buffer, which it copies into a PcmRing
//   and sends back to be used again, so a block costs no garbage. Every block's worth
//   of frames it says how many it has played, and each time this tops its lead back up.
//   It takes no timer and no animation frame, so a hidden tab keeps its sound.
// - The lead starts at FEWEST_LEAD_BLOCKS, which is what a sound waits to be heard, and
//   grows a block each time the worklet runs dry while playing, up to MOST_LEAD_BLOCKS:
//   a page that keeps up stays quick, and one whose frames stall gets the room it needs.
// - Until the context has played SETTLE_MS after it starts, or after a hold lets go,
//   the lead is at least START_LEAD_BLOCKS. A device takes its frames in callbacks of
//   several blocks (512 frames in CI's Chromium), and a page is busiest as it starts:
//   the gesture, its release, the first sounds. A page late there by a few callbacks
//   would cut the first sound it plays, before the lead could grow.
// - The worklet plays what it has and silence after that, and counts neither as lost:
//   the mix is only asked for what will be heard, so a late page delays the sound.
// - Nothing is shared but messages. So this needs a secure context, as AudioWorklet
//   does (HTTPS, or localhost), and no cross-origin isolation, no special headers and
//   no atomics. Where there is no worklet, `shuyi_sound_open` says 0 and Rust carries
//   on silently. The worklet's code loads from a blob: URL, which a page's own Content
//   Security Policy has to allow in `script-src`.
// - A timer asks for the frames that time passes and discards them until the first
//   gesture (each key, click and touch resumes a context that doesn't play), so what
//   plays keeps its place on the player's clock and its commands are heard.
// - From the gesture the context is starting, which takes a device a moment, and the
//   mix waits for it: a sound asked for on that gesture, or as a hold lets go, is heard
//   whole and that moment late. A context that hasn't run within START_MS goes back to
//   the timer, so one that never runs doesn't stop the player's clock.
// - The system may take the output away: Safari's context goes `interrupted` as the
//   screen turns off, or says `running` while its clock stands still and nothing is
//   heard (WebKit bugs 281955, 263627 and 276687, ticket 4825). So a context plays only
//   while it says `running` and its clock hasn't been seen to stand. One that doesn't is
//   resumed, and one that stands is suspended first: at TRIES after the page is shown
//   or an output that played is lost, then once at each key, click or touch. The mix
//   meanwhile waits and then is discarded, as for a context that is starting, so what
//   comes back is the sound of that moment.
// - While Rust holds the output, nothing here starts it.
(function () {
    "use strict";

    // Keep equal to PLUGIN_VERSION in crates/sound-out/src/sys.rs.
    var VERSION = 1;

    // How many blocks the worklet is kept ahead by, at first and at most, and how many
    // its ring holds.
    var FEWEST_LEAD_BLOCKS = 4;
    var MOST_LEAD_BLOCKS = 16;
    var RING_BLOCKS = 32;
    // The least lead while the context starts, and for how long it plays, in
    // milliseconds, before the lead comes back down.
    var START_LEAD_BLOCKS = 8;
    var SETTLE_MS = 1000;
    // How often the timer looks, in milliseconds, before the context runs.
    var IDLE_MS = 20;
    // How long the mix waits for a context that is starting, in milliseconds.
    var START_MS = 2000;
    // When a context that should play is tried, in milliseconds from the page's return
    // or the output's loss, and how long one that stood still stays suspended.
    var TRIES = [0, 250, 750, 1750];
    var RESTART_MS = 250;
    // A clock stands still once this many looks in a row, over this many milliseconds,
    // read the same time. Looks further apart than LOOK_GAP_MS don't count together: after
    // a long frame the page may read an old time once.
    var STILL_LOOKS = 3;
    var STILL_MS = 250;
    var LOOK_GAP_MS = 250;

    // A ring of frames for one writer and one reader, whose counters run on, wrapping
    // at 2^32, so the two are compared by their difference alone. The worklet runs it
    // from a string of its source, and CI's ring test reads it from this plugin's `ring`.
    class PcmRing {
        constructor(frames) {
            var capacity = 1;
            while (capacity < frames) {
                capacity *= 2;
            }
            this.capacity = capacity;
            this.samples = new Int16Array(capacity * 2);
            this.written = 0;
            this.taken = 0;
        }
        // How many frames it holds.
        held() {
            return (this.written - this.taken) >>> 0;
        }
        // Takes as many whole frames of `block`, interleaved, as there is room for.
        write(block) {
            var frames = Math.min(block.length >> 1, this.capacity - this.held());
            var mask = this.capacity - 1;
            for (var i = 0; i < frames; i++) {
                var at = ((this.written + i) & mask) * 2;
                this.samples[at] = block[i * 2];
                this.samples[at + 1] = block[i * 2 + 1];
            }
            this.written = (this.written + frames) >>> 0;
            return frames;
        }
        // Fills `left` and `right` as floats, silence past what it holds, and says
        // how many frames were real.
        read(left, right) {
            var frames = Math.min(left.length, this.held());
            var mask = this.capacity - 1;
            for (var i = 0; i < frames; i++) {
                var at = ((this.taken + i) & mask) * 2;
                left[i] = this.samples[at] / 32768;
                right[i] = this.samples[at + 1] / 32768;
            }
            for (var rest = frames; rest < left.length; rest++) {
                left[rest] = 0;
                right[rest] = 0;
            }
            this.taken = (this.taken + frames) >>> 0;
            return frames;
        }
    }

    // The worklet's processor, run there as a string of its source after PcmRing's.
    function worklet_scope() {
        class Output extends AudioWorkletProcessor {
            constructor(options) {
                super();
                this.ring = new PcmRing(options.processorOptions.frames);
                this.report_every = options.processorOptions.report;
                this.played = 0;
                this.silent = 0;
                this.since = 0;
                this.port.onmessage = (event) => {
                    this.ring.write(new Int16Array(event.data));
                    this.port.postMessage({ back: event.data }, [event.data]);
                };
            }
            process(inputs, outputs) {
                var left = outputs[0][0];
                var right = outputs[0][1] || new Float32Array(left.length);
                var real = this.ring.read(left, right);
                this.played = (this.played + real) >>> 0;
                this.silent = (this.silent + left.length - real) >>> 0;
                this.since += left.length;
                if (this.since >= this.report_every) {
                    this.since = 0;
                    this.port.postMessage({ played: this.played, silent: this.silent });
                }
                return true;
            }
        }
        registerProcessor("shuyi-sound", Output);
    }

    var context = null;
    var node = null;
    var rate = 0;
    var block = 0;
    var sent = 0;
    var played = 0;
    var lead_blocks = FEWEST_LEAD_BLOCKS;
    var silent = 0;
    var spare = [];
    var held = false;
    var last_idle = 0;
    var timer = null;
    var gestured = false;
    var starting_since = -1;
    var settling = true;
    var settle_from = -1;
    // The context's clock as last read, when, since when it reads that, and how many
    // looks in a row did (0 before the first).
    var clock = 0;
    var looked = 0;
    var same_from = 0;
    var same_looks = 0;
    // Whether the clock is judged to stand, and whether it has yet to move since it was.
    var standing = false;
    var doubted = false;
    // Since when the context has really played, or -1, and whether it ever has.
    var playing_since = -1;
    var ever_played = false;
    // The tries under way: from when, and the next one's place in TRIES.
    var tries_from = 0;
    var next_try = TRIES.length;
    // When a context suspended for standing still is resumed, or -1.
    var restart_at = -1;
    var vets = [];

    // The next block of the mix, or null while Rust has no output open.
    function next_block() {
        var at = wasm_exports.shuyi_sound_fill(block);
        return at === 0 ? null : new Int16Array(wasm_memory.buffer, at, block * 2);
    }

    // How many blocks the worklet is kept ahead by now.
    function lead() {
        return settling ? Math.max(lead_blocks, START_LEAD_BLOCKS) : lead_blocks;
    }

    // Keeps the worklet its lead ahead.
    function top_up() {
        if (held) {
            return;
        }
        while (((sent - played) >>> 0) + block <= lead() * block) {
            var frames = next_block();
            if (frames === null) {
                return;
            }
            var buffer = spare.pop() || new ArrayBuffer(block * 4);
            new Int16Array(buffer).set(frames);
            node.port.postMessage(buffer, [buffer]);
            sent = (sent + block) >>> 0;
        }
    }

    function on_message(event) {
        if (event.data.back) {
            spare.push(event.data.back);
        } else {
            // Ran dry since the last word, once it had begun: a block more of lead.
            if (event.data.silent !== silent && played !== 0) {
                lead_blocks = Math.min(lead_blocks + 1, MOST_LEAD_BLOCKS);
            }
            silent = event.data.silent;
            played = event.data.played;
            // Settled once it has played SETTLE_MS from its first word after a start.
            if (settling && settle_from < 0) {
                settle_from = played;
            } else if (settling && ((played - settle_from) >>> 0) >= (rate * SETTLE_MS) / 1000) {
                settling = false;
            }
            top_up();
        }
    }

    // Letting a context go on starts the device again, and with it the start's lead.
    function settle_again() {
        settling = true;
        settle_from = -1;
    }

    // Whether the page has had the gesture that lets its context run. Escape and the
    // modifier keys aren't one, though the page resumes on them too.
    function activated() {
        var activation = window.navigator.userActivation;
        return activation ? activation.hasBeenActive : gestured;
    }

    // Whether the browser lets the context run: after a gesture, or as it has before.
    function may_start() {
        return ever_played || activated();
    }

    // Whether what is mixed now is heard, as far as the page can tell.
    function plays() {
        return node !== null && context.state === "running" && !doubted;
    }

    // Reads the context's clock: whether it moved since the last look, and, when it
    // hasn't for a while, that it stands.
    function look(now) {
        if (held || restart_at >= 0 || !node || context.state !== "running") {
            same_looks = 0;
            standing = false;
            return false;
        }
        var first = same_looks === 0;
        var moved = !first && context.currentTime !== clock;
        if (first || moved || now - looked > LOOK_GAP_MS) {
            same_looks = 1;
            same_from = now;
            standing = false;
        } else {
            same_looks += 1;
            if (same_looks >= STILL_LOOKS && now - same_from >= STILL_MS) {
                standing = true;
                doubted = true;
            }
        }
        if (moved) {
            doubted = false;
            ever_played = true;
            if (playing_since < 0) {
                playing_since = now;
            }
        }
        clock = context.currentTime;
        looked = now;
        return moved;
    }

    // A resume or a suspend may settle after a new hold: the hold wins.
    function keep_held() {
        if (held && context.state === "running") {
            suspend();
        }
    }

    // A browser may refuse either. The next try, or the next gesture, asks again.
    function refused() {}

    function suspend() {
        context.suspend().then(null, refused);
    }

    function resume() {
        context.resume().then(keep_held, refused);
    }

    // Starts the context unless it is held, closed or playing.
    function mend(now) {
        // One suspended for standing still is resumed by the timer alone: a resume
        // right behind the suspend may change nothing.
        if (held || restart_at >= 0 || context.state === "closed") {
            return;
        }
        if (context.state !== "running") {
            resume();
        } else if (standing) {
            standing = false;
            same_looks = 0;
            restart_at = now + RESTART_MS;
            suspend();
        }
    }

    // The tries that are due, and the resume after a suspend.
    function try_on(now) {
        if (held) {
            return;
        }
        var due = false;
        while (next_try < TRIES.length && now - tries_from >= TRIES[next_try]) {
            next_try += 1;
            due = true;
        }
        if (due && may_start()) {
            mend(now);
        }
        // After the tries: one due at the same look would resume it twice.
        if (restart_at >= 0 && now >= restart_at) {
            restart_at = -1;
            resume();
        }
    }

    function start_tries(now) {
        tries_from = now;
        next_try = 0;
        try_on(now);
    }

    // The page is back. A hold of Rust's is let go at the next frame, and tries then.
    function on_shown() {
        if (!held && window.document.visibilityState !== "hidden") {
            start_tries(performance.now());
        }
    }

    // A browser may let a context run only from inside the gesture's own event.
    function on_gesture() {
        gestured = true;
        mend(performance.now());
    }

    // While the context doesn't play, or with none: the frames time has passed, discarded.
    function idle(now, moved) {
        if (held || (context && plays())) {
            // One that only says it runs, as it starts, hasn't ended the wait yet.
            if (held || moved) {
                last_idle = now;
                starting_since = -1;
            }
            return;
        }
        if (context && may_start()) {
            if (starting_since < 0) {
                starting_since = now;
                settle_again();
                // One that played a while is tried at once. One lost again sooner has
                // the tries it was given, so they end.
                if (playing_since >= 0 && last_idle - playing_since >= SETTLE_MS) {
                    start_tries(now);
                }
                playing_since = -1;
            }
            // Starting: the mix waits, and catches up on the clock if it gives up.
            if (now - starting_since < START_MS) {
                return;
            }
        }
        var block_ms = (block * 1000) / rate;
        while (now - last_idle >= block_ms) {
            if (next_block() === null) {
                return;
            }
            last_idle += block_ms;
        }
    }

    function tick() {
        var now = performance.now();
        idle(now, context !== null && look(now));
        if (context) {
            try_on(now);
        }
    }

    function start_idle() {
        if (timer === null) {
            last_idle = performance.now();
            timer = setInterval(tick, IDLE_MS);
        }
    }

    function connect() {
        node = new AudioWorkletNode(context, "shuyi-sound", {
            numberOfInputs: 0,
            numberOfOutputs: 1,
            outputChannelCount: [2],
            processorOptions: { frames: RING_BLOCKS * block, report: block },
        });
        node.port.onmessage = on_message;
        node.connect(context.destination);
        // Ahead from the first moment it runs, not from its first word: a sound played
        // on the gesture that starts the context would begin with a gap.
        top_up();
    }

    function register_plugin(importObject) {
        // Opens the output at about `wanted` frames a second, `frames` at a time, and
        // returns the rate it runs at, or 0 where this page can't. `discard` never
        // makes a sound: only the timer asks.
        importObject.env.shuyi_sound_open = function (wanted, frames, discard) {
            rate = wanted;
            block = frames;
            if (discard) {
                start_idle();
                return rate;
            }
            if (context) {
                return context.sampleRate;
            }
            var Base = window.AudioContext || window.webkitAudioContext;
            if (!Base || !window.isSecureContext) {
                return 0;
            }
            var opened;
            try {
                // Every browser with a worklet honours the rate, or refuses it here,
                // so the mix can be made for it before the context exists.
                opened = new Base({ sampleRate: wanted, latencyHint: "interactive" });
            } catch (error) {
                return 0;
            }
            if (!opened.audioWorklet || opened.sampleRate !== wanted) {
                opened.close();
                return 0;
            }
            context = opened;
            context.addEventListener("statechange", function () {
                keep_held();
                if (node && context.state === "running") {
                    top_up();
                }
            });
            ["keydown", "mousedown", "touchend"].forEach(function (type) {
                window.document.addEventListener(type, on_gesture, true);
            });
            window.document.addEventListener("visibilitychange", on_shown);
            window.addEventListener("pageshow", on_shown);
            window.addEventListener("focus", on_shown);
            start_idle();
            var source = PcmRing.toString() + "\n(" + worklet_scope.toString() + ")();";
            var url = URL.createObjectURL(new Blob([source], { type: "application/javascript" }));
            opened.audioWorklet.addModule(url).then(connect, function (error) {
                console.warn("audio: the sound worklet didn't load: " + error);
            });
            return rate;
        };
        // Holds the output, or lets it go on if `on` is 0.
        importObject.env.shuyi_sound_hold = function (on) {
            var was = held;
            held = on !== 0;
            if (!context || context.state === "closed") {
                return;
            }
            restart_at = -1;
            next_try = TRIES.length;
            if (held) {
                playing_since = -1;
                suspend();
                return;
            }
            if (was) {
                settle_again();
            }
            // Whatever it says: the hold's suspend may not have settled. Then the
            // tries after the first, which this is.
            resume();
            tries_from = performance.now();
            next_try = 1;
        };
        // Starts the browser's own decoder on a file, to learn whether it can read it.
        // A number to ask `shuyi_sound_vetted` about. It takes no gesture: an offline
        // context never reaches a device.
        importObject.env.shuyi_sound_vet = function (at, bytes) {
            var number = vets.length;
            var Offline = window.OfflineAudioContext || window.webkitOfflineAudioContext;
            // Without a decoder to ask, refused at once.
            vets.push(Offline ? 0 : 2);
            if (Offline) {
                var copy = new Uint8Array(wasm_memory.buffer, at, bytes).slice().buffer;
                new Offline(1, 1, 44100).decodeAudioData(copy).then(
                    function () {
                        vets[number] = 1;
                    },
                    function () {
                        vets[number] = 2;
                    }
                );
            }
            return number;
        };
        // 0 while the browser decodes, 1 if it read the file, 2 if it refused it.
        importObject.env.shuyi_sound_vetted = function (number) {
            return vets[number] || 0;
        };
    }

    miniquad_add_plugin({
        register_plugin: register_plugin,
        name: "shuyi_sound",
        version: VERSION,
        ring: PcmRing
    });
})();
