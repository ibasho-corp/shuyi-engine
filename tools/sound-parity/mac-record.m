// macOS's recorder for the sound parity gates (ticket 3348): a device's input, read
// through the system's documented Core Audio interfaces (`AudioHardware.h`), as `parec`
// reads a null sink's monitor on Linux and `wasapi.py` an endpoint's loopback on
// Windows. On a runner the device is Shuyi Loopback (`loopback/`), whose input is what
// its output played. CI builds it in the job, and nothing of it ships.
//
//   mac-record devices        each device, a JSON object a line
//   mac-record use NAME       the device named NAME becomes the default output
//   mac-record record NAME    the input of the device named NAME, until SIGTERM
//
// A recording is 16-bit stereo at the device's own rate on stdout, as `parec` writes.
// Its first line on stderr says the device, its rate and its channels; after that a
// line says each time frames were lost (`"event":"lost"`): a jump in the input's sample
// time, the device's I/O overloaded, the ring to the writer full, or the machine
// stopped (`stopped_ms`), when what was due to be played wasn't. It decides nothing,
// as `capture.py` doesn't.
//
//   xcrun clang -fobjc-arc -O2 -framework CoreAudio -framework Foundation -o mac-record mac-record.m

#import <CoreAudio/CoreAudio.h>
#import <Foundation/Foundation.h>
#include <errno.h>
#include <mach/mach.h>
#include <mach/mach_time.h>
#include <mach/thread_policy.h>
#include <math.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

// The ring between the device's I/O thread and the writer: about 3 seconds at 44,100 Hz.
#define RING_FRAMES (1u << 17)
// How many losses are kept to be said; more are counted, not placed.
#define EVENTS 256u

static int16_t ring[RING_FRAMES * 2];
// Frames the I/O thread has put in the ring, and the writer has taken out.
static _Atomic uint64_t put;
static _Atomic uint64_t taken;
// Each loss: the frame it was at, how many went (none known for an overload or a
// stop), whether the device's I/O overloaded, how long the machine stopped, and
// whether it is written yet: the I/O thread and the overload's listener both add them.
static struct {
    uint64_t at;
    uint64_t frames;
    int overload;
    uint64_t stopped_ms;
    _Atomic int ready;
} events[EVENTS];
static _Atomic uint32_t event_count;
static volatile sig_atomic_t stopping;
// The I/O thread's next sample time.
static Float64 next_sample = -1;
// The watchdog's nap, and how much later than that it may wake, in milliseconds,
// before the machine is said to have stopped (ticket 3360). On a runner the virtual
// machine stops now and then for 16 to 280 ms: what was due to be played then is
// never written, so the input reads it as exact zeros with no jump in its time, and
// a timing measured across it is that much longer. A gap of two cycles of 512 frames
// (23 ms) got past a threshold of 15 ms, so it is under one cycle's 11.6 ms. The
// watchdog is a thread of Core Audio's kind, a time constraint, so only a stop of the
// machine keeps it late.
#define NAP_MS 5u
#define STOPPED_MS 8u

static AudioObjectPropertyAddress address(AudioObjectPropertySelector selector, AudioObjectPropertyScope scope) {
    AudioObjectPropertyAddress a = {selector, scope, kAudioObjectPropertyElementMain};
    return a;
}

static void check(OSStatus status, const char *what) {
    if (status == noErr) {
        return;
    }
    UInt32 big = CFSwapInt32HostToBig((UInt32)status);
    char code[5] = {0};
    memcpy(code, &big, 4);
    for (int i = 0; i < 4; i++) {
        if (code[i] < 32 || code[i] > 126) {
            code[i] = '?';
        }
    }
    fprintf(stderr, "mac-record: %s: %d ('%s')\n", what, (int)status, code);
    exit(1);
}

static NSString *string_of(AudioObjectID object, AudioObjectPropertySelector selector) {
    AudioObjectPropertyAddress a = address(selector, kAudioObjectPropertyScopeGlobal);
    CFStringRef value = NULL;
    UInt32 size = sizeof(value);
    if (AudioObjectGetPropertyData(object, &a, 0, NULL, &size, &value) != noErr || value == NULL) {
        return @"";
    }
    return CFBridgingRelease(value);
}

static AudioObjectID default_output(void) {
    AudioObjectPropertyAddress a = address(kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal);
    AudioObjectID device = kAudioObjectUnknown;
    UInt32 size = sizeof(device);
    check(AudioObjectGetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, &size, &device), "the default output");
    return device;
}

static Float64 rate_of(AudioObjectID device) {
    AudioObjectPropertyAddress a = address(kAudioDevicePropertyNominalSampleRate, kAudioObjectPropertyScopeGlobal);
    Float64 rate = 0;
    UInt32 size = sizeof(rate);
    AudioObjectGetPropertyData(device, &a, 0, NULL, &size, &rate);
    return rate;
}

// A device's channels in one direction, and how its buffers hold them.
static UInt32 channels_of(AudioObjectID device, AudioObjectPropertyScope scope, NSMutableArray *buffers) {
    AudioObjectPropertyAddress a = address(kAudioDevicePropertyStreamConfiguration, scope);
    UInt32 size = 0;
    if (AudioObjectGetPropertyDataSize(device, &a, 0, NULL, &size) != noErr || size == 0) {
        return 0;
    }
    AudioBufferList *list = malloc(size);
    UInt32 channels = 0;
    if (AudioObjectGetPropertyData(device, &a, 0, NULL, &size, list) == noErr) {
        for (UInt32 i = 0; i < list->mNumberBuffers; i++) {
            channels += list->mBuffers[i].mNumberChannels;
            [buffers addObject:@(list->mBuffers[i].mNumberChannels)];
        }
    }
    free(list);
    return channels;
}

static NSArray<NSNumber *> *all_devices(void) {
    AudioObjectPropertyAddress a = address(kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal);
    UInt32 size = 0;
    check(AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &a, 0, NULL, &size), "the devices' count");
    AudioObjectID *ids = malloc(size > 0 ? size : 1);
    check(AudioObjectGetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, &size, ids), "the devices");
    NSMutableArray *out = [NSMutableArray array];
    for (UInt32 i = 0; i < size / sizeof(AudioObjectID); i++) {
        [out addObject:@(ids[i])];
    }
    free(ids);
    return out;
}

static NSDictionary *describe(AudioObjectID device) {
    NSMutableArray *ins = [NSMutableArray array];
    NSMutableArray *outs = [NSMutableArray array];
    return @{
        @"name" : string_of(device, kAudioObjectPropertyName),
        @"uid" : string_of(device, kAudioDevicePropertyDeviceUID),
        @"rate" : @(rate_of(device)),
        @"inputs" : @(channels_of(device, kAudioObjectPropertyScopeInput, ins)),
        @"outputs" : @(channels_of(device, kAudioObjectPropertyScopeOutput, outs)),
        @"default_output" : @(device == default_output()),
    };
}

static void say(FILE *to, NSDictionary *object) {
    NSData *json = [NSJSONSerialization dataWithJSONObject:object options:NSJSONWritingSortedKeys error:nil];
    fprintf(to, "%.*s\n", (int)json.length, (const char *)json.bytes);
    fflush(to);
}

// The device named `name` with channels in `scope`: a system may give one name to a
// device's input and output halves.
static AudioObjectID named(const char *name, AudioObjectPropertyScope scope) {
    NSString *wanted = [NSString stringWithUTF8String:name];
    for (NSNumber *device in all_devices()) {
        NSMutableArray *buffers = [NSMutableArray array];
        if ([string_of(device.unsignedIntValue, kAudioObjectPropertyName) isEqualToString:wanted] &&
            channels_of(device.unsignedIntValue, scope, buffers) > 0) {
            return device.unsignedIntValue;
        }
    }
    fprintf(stderr, "mac-record: no device named %s has %s\n", name, scope == kAudioObjectPropertyScopeInput ? "inputs" : "outputs");
    exit(1);
}

static int use(const char *name) {
    AudioObjectID device = named(name, kAudioObjectPropertyScopeOutput);
    AudioObjectPropertySelector defaults[] = {kAudioHardwarePropertyDefaultOutputDevice, kAudioHardwarePropertyDefaultSystemOutputDevice};
    for (int i = 0; i < 2; i++) {
        AudioObjectPropertyAddress a = address(defaults[i], kAudioObjectPropertyScopeGlobal);
        check(AudioObjectSetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, sizeof(device), &device), "a default output");
    }
    // The default changes on the server's time.
    for (int i = 0; i < 500; i++) {
        if (default_output() == device) {
            say(stdout, describe(device));
            return 0;
        }
        usleep(10000);
    }
    fprintf(stderr, "mac-record: %s didn't become the default output\n", name);
    return 1;
}

static void lose(uint64_t at, uint64_t frames, int overload, uint64_t stopped_ms) {
    uint32_t n = atomic_fetch_add_explicit(&event_count, 1, memory_order_acq_rel);
    if (n < EVENTS) {
        events[n].at = at;
        events[n].frames = frames;
        events[n].overload = overload;
        events[n].stopped_ms = stopped_ms;
        atomic_store_explicit(&events[n].ready, 1, memory_order_release);
    }
}

// The watchdog: wakes every NAP_MS and says each wake STOPPED_MS or more late as a
// stop of the machine, until the recording stops.
static void *watch(void *unused) {
    mach_timebase_info_data_t timebase;
    mach_timebase_info(&timebase);
    uint64_t ms = 1000000ull * timebase.denom / timebase.numer;
    thread_time_constraint_policy_data_t policy = {
        .period = (uint32_t)(NAP_MS * ms),
        .computation = (uint32_t)(ms / 2),
        .constraint = (uint32_t)(NAP_MS * ms),
        .preemptible = 1,
    };
    check(thread_policy_set(pthread_mach_thread_np(pthread_self()), THREAD_TIME_CONSTRAINT_POLICY, (thread_policy_t)&policy,
              THREAD_TIME_CONSTRAINT_POLICY_COUNT),
        "the watchdog's time constraint");
    while (!stopping) {
        uint64_t before = mach_absolute_time();
        usleep(NAP_MS * 1000u);
        uint64_t took = (mach_absolute_time() - before) / ms;
        if (took >= NAP_MS + STOPPED_MS) {
            lose(atomic_load_explicit(&put, memory_order_acquire), 0, 0, took - NAP_MS);
        }
    }
    return NULL;
}

static int16_t sample(float value) {
    float scaled = value * 32768.0f;
    if (scaled >= 32767.0f) {
        return 32767;
    }
    if (scaled <= -32768.0f) {
        return -32768;
    }
    return (int16_t)lrintf(scaled);
}

// On the device's I/O thread: its first two input channels, into the ring.
static void take(const AudioBufferList *input, const AudioTimeStamp *when) {
    const float *data[2] = {NULL, NULL};
    UInt32 stride[2] = {0, 0};
    UInt32 frames = 0;
    UInt32 channel = 0;
    for (UInt32 b = 0; b < input->mNumberBuffers && channel < 2; b++) {
        const AudioBuffer *buffer = &input->mBuffers[b];
        for (UInt32 c = 0; c < buffer->mNumberChannels && channel < 2; c++, channel++) {
            if (buffer->mData != NULL) {
                data[channel] = (const float *)buffer->mData + c;
                stride[channel] = buffer->mNumberChannels;
                frames = buffer->mDataByteSize / (UInt32)sizeof(float) / buffer->mNumberChannels;
            }
        }
    }
    if (data[0] == NULL || data[1] == NULL) {
        return;
    }
    uint64_t at = atomic_load_explicit(&put, memory_order_relaxed);
    if ((when->mFlags & kAudioTimeStampSampleTimeValid) != 0) {
        if (next_sample >= 0 && when->mSampleTime > next_sample + 0.5) {
            lose(at, (uint64_t)(when->mSampleTime - next_sample + 0.5), 0, 0);
        }
        next_sample = when->mSampleTime + frames;
    }
    for (UInt32 f = 0; f < frames; f++) {
        if (at - atomic_load_explicit(&taken, memory_order_acquire) >= RING_FRAMES) {
            lose(at, frames - f, 0, 0);
            break;
        }
        uint64_t slot = at % RING_FRAMES;
        ring[slot * 2] = sample(data[0][f * stride[0]]);
        ring[slot * 2 + 1] = sample(data[1][f * stride[1]]);
        at++;
    }
    atomic_store_explicit(&put, at, memory_order_release);
}

static void stop(int signal) {
    stopping = 1;
}

// Writes what the ring holds to stdout, and says each new loss: -1 once the reader
// has gone.
static int drain(uint32_t *said) {
    uint64_t end = atomic_load_explicit(&put, memory_order_acquire);
    uint64_t from = atomic_load_explicit(&taken, memory_order_relaxed);
    while (from < end) {
        uint64_t slot = from % RING_FRAMES;
        uint64_t run = end - from;
        if (run > RING_FRAMES - slot) {
            run = RING_FRAMES - slot;
        }
        const char *bytes = (const char *)&ring[slot * 2];
        size_t left = (size_t)run * 4;
        while (left > 0) {
            ssize_t wrote = write(STDOUT_FILENO, bytes, left);
            if (wrote < 0 && errno == EINTR) {
                continue;
            }
            if (wrote < 0) {
                return -1;
            }
            bytes += wrote;
            left -= (size_t)wrote;
        }
        from += run;
        atomic_store_explicit(&taken, from, memory_order_release);
    }
    uint32_t count = atomic_load_explicit(&event_count, memory_order_acquire);
    while (*said < count) {
        uint32_t n = *said;
        if (n < EVENTS && !atomic_load_explicit(&events[n].ready, memory_order_acquire)) {
            break;
        }
        if (n < EVENTS) {
            say(stderr, @{
                @"event" : @"lost",
                @"at" : @(events[n].at),
                @"frames" : @(events[n].frames),
                @"overload" : @(events[n].overload != 0),
                @"stopped_ms" : @(events[n].stopped_ms),
            });
        } else if (n == EVENTS) {
            say(stderr, @{@"event" : @"lost", @"at" : @(end), @"frames" : @0, @"more" : @(count - EVENTS)});
        }
        (*said)++;
    }
    return 0;
}

static int record(const char *name) {
    AudioObjectID device = named(name, kAudioObjectPropertyScopeInput);
    NSMutableArray *buffers = [NSMutableArray array];
    UInt32 channels = channels_of(device, kAudioObjectPropertyScopeInput, buffers);
    if (channels < 2) {
        fprintf(stderr, "mac-record: %s has %u inputs, not 2\n", name, (unsigned)channels);
        return 1;
    }
    signal(SIGTERM, stop);
    signal(SIGINT, stop);
    signal(SIGPIPE, SIG_IGN);
    AudioDeviceIOProcID proc = NULL;
    // No queue: the block runs on the device's own I/O thread.
    check(AudioDeviceCreateIOProcIDWithBlock(&proc, device, NULL,
              ^(const AudioTimeStamp *now, const AudioBufferList *input, const AudioTimeStamp *input_time,
                  AudioBufferList *output, const AudioTimeStamp *output_time) {
                  take(input, input_time);
              }),
        "the recording's callback");
    say(stderr, @{@"event" : @"recording", @"device" : string_of(device, kAudioObjectPropertyName), @"rate" : @(rate_of(device)), @"channels" : @2});
    AudioObjectPropertyAddress overload = address(kAudioDeviceProcessorOverload, kAudioObjectPropertyScopeGlobal);
    dispatch_queue_t queue = dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0);
    AudioObjectPropertyListenerBlock listener = ^(UInt32 count, const AudioObjectPropertyAddress *addresses) {
        lose(atomic_load_explicit(&put, memory_order_acquire), 0, 1, 0);
    };
    check(AudioObjectAddPropertyListenerBlock(device, &overload, queue, listener), "the overload's listener");
    check(AudioDeviceStart(device, proc), "the recording's start");
    pthread_t watchdog;
    if (pthread_create(&watchdog, NULL, watch, NULL) != 0) {
        fprintf(stderr, "mac-record: the watchdog didn't start\n");
        return 1;
    }
    uint32_t said = 0;
    while (!stopping && drain(&said) == 0) {
        usleep(5000);
    }
    stopping = 1;
    pthread_join(watchdog, NULL);
    AudioDeviceStop(device, proc);
    AudioObjectRemovePropertyListenerBlock(device, &overload, queue, listener);
    drain(&said);
    AudioDeviceDestroyIOProcID(device, proc);
    return 0;
}

int main(int argc, const char **argv) {
    @autoreleasepool {
        // The server's notices on a thread of its own: this tool runs no run loop.
        CFRunLoopRef none = NULL;
        AudioObjectPropertyAddress a = address(kAudioHardwarePropertyRunLoop, kAudioObjectPropertyScopeGlobal);
        AudioObjectSetPropertyData(kAudioObjectSystemObject, &a, 0, NULL, sizeof(none), &none);
        if (argc == 2 && strcmp(argv[1], "devices") == 0) {
            for (NSNumber *device in all_devices()) {
                say(stdout, describe(device.unsignedIntValue));
            }
            return 0;
        }
        if (argc == 3 && strcmp(argv[1], "use") == 0) {
            return use(argv[2]);
        }
        if (argc == 3 && strcmp(argv[1], "record") == 0) {
            return record(argv[2]);
        }
    }
    fprintf(stderr, "usage: mac-record devices | use NAME | record NAME\n");
    return 2;
}
