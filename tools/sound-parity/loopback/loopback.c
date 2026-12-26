// Shuyi Loopback (ticket 3348): an output device whose input gives back, sample for
// sample, the mix its output was given, for the sound parity gates' recordings on a
// hosted macOS runner, which has no device that does. An Audio Server plug-in written
// from Apple's documentation of `AudioServerPlugIn.h`; CI builds it, signs it ad hoc
// and installs it (`install-loopback.sh`), and nothing of it ships.
//
// One device, "Shuyi Loopback", with one stereo output stream and one stereo input
// stream, 32-bit floats at 44,100 Hz alone: the corpus's rate, so nothing on the way
// resamples. Its clock is the host's. The mix written for each sample time goes into
// a ring, and reading the input at that sample time takes it out, leaving silence, so a
// moment nothing played reads as exact zeros. It has no controls: nothing scales it.

#include <CoreAudio/AudioServerPlugIn.h>
#include <mach/mach_time.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stddef.h>
#include <string.h>

#define RATE 44100.0
#define CHANNELS 2
// The ring, in frames: well over a second, far more than an I/O cycle's span from
// what is written to what is read. A power of two.
#define RING_FRAMES 65536u
// Frames between two of the clock's time stamps.
#define PERIOD 16384u
#define NAME "Shuyi Loopback"
#define DEVICE_UID "ShuyiLoopback"
#define MANUFACTURER "Shuyi Engine"

enum {
    PLUGIN = kAudioObjectPlugInObject,
    DEVICE = 2,
    INPUT = 3,
    OUTPUT = 4,
};

static AudioServerPlugInHostRef host;
static _Atomic UInt32 references = 1;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static UInt32 running;
static UInt64 anchor;
static UInt64 periods;
static Float64 ticks_per_frame;
static float ring[RING_FRAMES * CHANNELS];

static AudioStreamBasicDescription format(void) {
    AudioStreamBasicDescription description = {
        .mSampleRate = RATE,
        .mFormatID = kAudioFormatLinearPCM,
        .mFormatFlags = kAudioFormatFlagIsFloat | kAudioFormatFlagsNativeEndian | kAudioFormatFlagIsPacked,
        .mBytesPerPacket = CHANNELS * sizeof(float),
        .mFramesPerPacket = 1,
        .mBytesPerFrame = CHANNELS * sizeof(float),
        .mChannelsPerFrame = CHANNELS,
        .mBitsPerChannel = 32,
    };
    return description;
}

static Boolean is_stream(AudioObjectID object) {
    return object == INPUT || object == OUTPUT;
}

// The streams a scope of the device holds.
static UInt32 streams_of(AudioObjectPropertyScope scope, AudioObjectID *out) {
    UInt32 count = 0;
    if (scope != kAudioObjectPropertyScopeOutput) {
        out[count++] = INPUT;
    }
    if (scope != kAudioObjectPropertyScopeInput) {
        out[count++] = OUTPUT;
    }
    return count;
}

static Boolean has(AudioObjectID object, const AudioObjectPropertyAddress *address) {
    switch (address->mSelector) {
    case kAudioObjectPropertyBaseClass:
    case kAudioObjectPropertyClass:
    case kAudioObjectPropertyOwner:
    case kAudioObjectPropertyOwnedObjects:
        return object == PLUGIN || object == DEVICE || is_stream(object);
    // The device's and the streams' latency are one selector.
    case kAudioDevicePropertyLatency:
        return object == DEVICE || is_stream(object);
    case kAudioObjectPropertyManufacturer:
        return object == PLUGIN || object == DEVICE;
    case kAudioPlugInPropertyDeviceList:
    case kAudioPlugInPropertyTranslateUIDToDevice:
    case kAudioPlugInPropertyResourceBundle:
        return object == PLUGIN;
    case kAudioObjectPropertyName:
    case kAudioObjectPropertyControlList:
    case kAudioDevicePropertyDeviceUID:
    case kAudioDevicePropertyModelUID:
    case kAudioDevicePropertyTransportType:
    case kAudioDevicePropertyRelatedDevices:
    case kAudioDevicePropertyClockDomain:
    case kAudioDevicePropertyDeviceIsAlive:
    case kAudioDevicePropertyDeviceIsRunning:
    case kAudioDevicePropertyDeviceCanBeDefaultDevice:
    case kAudioDevicePropertyDeviceCanBeDefaultSystemDevice:
    case kAudioDevicePropertyStreams:
    case kAudioDevicePropertySafetyOffset:
    case kAudioDevicePropertyNominalSampleRate:
    case kAudioDevicePropertyAvailableNominalSampleRates:
    case kAudioDevicePropertyIsHidden:
    case kAudioDevicePropertyPreferredChannelsForStereo:
    case kAudioDevicePropertyPreferredChannelLayout:
    case kAudioDevicePropertyZeroTimeStampPeriod:
        return object == DEVICE;
    case kAudioStreamPropertyIsActive:
    case kAudioStreamPropertyDirection:
    case kAudioStreamPropertyTerminalType:
    case kAudioStreamPropertyStartingChannel:
    case kAudioStreamPropertyVirtualFormat:
    case kAudioStreamPropertyPhysicalFormat:
    case kAudioStreamPropertyAvailableVirtualFormats:
    case kAudioStreamPropertyAvailablePhysicalFormats:
        return is_stream(object);
    default:
        return false;
    }
}

// The size of a property's value; 0 for one this plug-in doesn't have.
static UInt32 size_of(AudioObjectID object, const AudioObjectPropertyAddress *address) {
    AudioObjectID streams[2];
    switch (address->mSelector) {
    case kAudioObjectPropertyBaseClass:
    case kAudioObjectPropertyClass:
        return sizeof(AudioClassID);
    case kAudioObjectPropertyOwner:
    case kAudioPlugInPropertyTranslateUIDToDevice:
        return sizeof(AudioObjectID);
    case kAudioObjectPropertyName:
    case kAudioObjectPropertyManufacturer:
    case kAudioPlugInPropertyResourceBundle:
    case kAudioDevicePropertyDeviceUID:
    case kAudioDevicePropertyModelUID:
        return sizeof(CFStringRef);
    case kAudioObjectPropertyOwnedObjects:
        if (object == PLUGIN) {
            return sizeof(AudioObjectID);
        }
        return object == DEVICE ? streams_of(address->mScope, streams) * sizeof(AudioObjectID) : 0;
    case kAudioDevicePropertyStreams:
        return streams_of(address->mScope, streams) * sizeof(AudioObjectID);
    case kAudioPlugInPropertyDeviceList:
    case kAudioDevicePropertyRelatedDevices:
        return sizeof(AudioObjectID);
    case kAudioObjectPropertyControlList:
        return 0;
    case kAudioDevicePropertyNominalSampleRate:
        return sizeof(Float64);
    case kAudioDevicePropertyAvailableNominalSampleRates:
        return sizeof(AudioValueRange);
    case kAudioDevicePropertyPreferredChannelsForStereo:
        return 2 * sizeof(UInt32);
    case kAudioDevicePropertyPreferredChannelLayout:
        return offsetof(AudioChannelLayout, mChannelDescriptions) + CHANNELS * sizeof(AudioChannelDescription);
    case kAudioStreamPropertyVirtualFormat:
    case kAudioStreamPropertyPhysicalFormat:
        return sizeof(AudioStreamBasicDescription);
    case kAudioStreamPropertyAvailableVirtualFormats:
    case kAudioStreamPropertyAvailablePhysicalFormats:
        return sizeof(AudioStreamRangedDescription);
    default:
        return sizeof(UInt32);
    }
}

static OSStatus get(AudioObjectID object, const AudioObjectPropertyAddress *address, UInt32 qualifier_size,
    const void *qualifier, UInt32 room, UInt32 *size, void *out) {
    UInt32 needed = size_of(object, address);
    if (room < needed) {
        return kAudioHardwareBadPropertySizeError;
    }
    *size = needed;
    AudioObjectID streams[2];
    UInt32 *word = out;
    switch (address->mSelector) {
    case kAudioObjectPropertyBaseClass:
        *(AudioClassID *)out = kAudioObjectClassID;
        return noErr;
    case kAudioObjectPropertyClass:
        *(AudioClassID *)out = object == PLUGIN ? kAudioPlugInClassID : object == DEVICE ? kAudioDeviceClassID : kAudioStreamClassID;
        return noErr;
    case kAudioObjectPropertyOwner:
        *(AudioObjectID *)out = object == PLUGIN ? kAudioObjectUnknown : object == DEVICE ? PLUGIN : DEVICE;
        return noErr;
    case kAudioObjectPropertyName:
        *(CFStringRef *)out = CFSTR(NAME);
        return noErr;
    case kAudioObjectPropertyManufacturer:
        *(CFStringRef *)out = CFSTR(MANUFACTURER);
        return noErr;
    case kAudioPlugInPropertyResourceBundle:
        *(CFStringRef *)out = CFSTR("");
        return noErr;
    case kAudioDevicePropertyDeviceUID:
        *(CFStringRef *)out = CFSTR(DEVICE_UID);
        return noErr;
    case kAudioDevicePropertyModelUID:
        *(CFStringRef *)out = CFSTR(DEVICE_UID "_Model");
        return noErr;
    case kAudioObjectPropertyOwnedObjects:
    case kAudioDevicePropertyStreams:
        if (object == PLUGIN) {
            *(AudioObjectID *)out = DEVICE;
        } else if (object == DEVICE) {
            UInt32 count = streams_of(address->mScope, streams);
            memcpy(out, streams, count * sizeof(AudioObjectID));
        }
        return noErr;
    case kAudioPlugInPropertyDeviceList:
    case kAudioDevicePropertyRelatedDevices:
        *(AudioObjectID *)out = DEVICE;
        return noErr;
    case kAudioPlugInPropertyTranslateUIDToDevice: {
        CFStringRef uid = qualifier_size == sizeof(CFStringRef) ? *(const CFStringRef *)qualifier : NULL;
        *(AudioObjectID *)out = uid != NULL && CFStringCompare(uid, CFSTR(DEVICE_UID), 0) == kCFCompareEqualTo ? DEVICE : kAudioObjectUnknown;
        return noErr;
    }
    case kAudioObjectPropertyControlList:
        return noErr;
    case kAudioDevicePropertyTransportType:
        *word = kAudioDeviceTransportTypeVirtual;
        return noErr;
    case kAudioDevicePropertyDeviceIsRunning:
        pthread_mutex_lock(&lock);
        *word = running > 0;
        pthread_mutex_unlock(&lock);
        return noErr;
    case kAudioDevicePropertyDeviceIsAlive:
    case kAudioDevicePropertyDeviceCanBeDefaultDevice:
    case kAudioDevicePropertyDeviceCanBeDefaultSystemDevice:
    case kAudioStreamPropertyIsActive:
    case kAudioStreamPropertyStartingChannel:
        *word = 1;
        return noErr;
    case kAudioDevicePropertyClockDomain:
    case kAudioDevicePropertyLatency:
    case kAudioDevicePropertySafetyOffset:
    case kAudioDevicePropertyIsHidden:
        *word = 0;
        return noErr;
    case kAudioStreamPropertyDirection:
        *word = object == INPUT;
        return noErr;
    case kAudioStreamPropertyTerminalType:
        *word = object == INPUT ? kAudioStreamTerminalTypeMicrophone : kAudioStreamTerminalTypeSpeaker;
        return noErr;
    case kAudioDevicePropertyZeroTimeStampPeriod:
        *word = PERIOD;
        return noErr;
    case kAudioDevicePropertyNominalSampleRate:
        *(Float64 *)out = RATE;
        return noErr;
    case kAudioDevicePropertyAvailableNominalSampleRates: {
        AudioValueRange range = {RATE, RATE};
        *(AudioValueRange *)out = range;
        return noErr;
    }
    case kAudioDevicePropertyPreferredChannelsForStereo:
        word[0] = 1;
        word[1] = 2;
        return noErr;
    case kAudioDevicePropertyPreferredChannelLayout: {
        AudioChannelLayout *layout = out;
        memset(layout, 0, needed);
        layout->mChannelLayoutTag = kAudioChannelLayoutTag_UseChannelDescriptions;
        layout->mNumberChannelDescriptions = CHANNELS;
        layout->mChannelDescriptions[0].mChannelLabel = kAudioChannelLabel_Left;
        layout->mChannelDescriptions[1].mChannelLabel = kAudioChannelLabel_Right;
        return noErr;
    }
    case kAudioStreamPropertyVirtualFormat:
    case kAudioStreamPropertyPhysicalFormat:
        *(AudioStreamBasicDescription *)out = format();
        return noErr;
    case kAudioStreamPropertyAvailableVirtualFormats:
    case kAudioStreamPropertyAvailablePhysicalFormats: {
        AudioStreamRangedDescription ranged = {format(), {RATE, RATE}};
        *(AudioStreamRangedDescription *)out = ranged;
        return noErr;
    }
    default:
        return kAudioHardwareUnknownPropertyError;
    }
}

static HRESULT query_interface(void *driver, REFIID uuid, LPVOID *out);
static ULONG add_ref(void *driver);
static ULONG release(void *driver);

static OSStatus initialize(AudioServerPlugInDriverRef driver, AudioServerPlugInHostRef given) {
    host = given;
    mach_timebase_info_data_t timebase;
    mach_timebase_info(&timebase);
    // Host ticks a second, then a frame.
    ticks_per_frame = 1e9 * timebase.denom / timebase.numer / RATE;
    return noErr;
}

static OSStatus create_device(AudioServerPlugInDriverRef driver, CFDictionaryRef description,
    const AudioServerPlugInClientInfo *client, AudioObjectID *out) {
    return kAudioHardwareUnsupportedOperationError;
}

static OSStatus destroy_device(AudioServerPlugInDriverRef driver, AudioObjectID device) {
    return kAudioHardwareUnsupportedOperationError;
}

static OSStatus client_change(AudioServerPlugInDriverRef driver, AudioObjectID device, const AudioServerPlugInClientInfo *client) {
    return noErr;
}

static OSStatus configuration(AudioServerPlugInDriverRef driver, AudioObjectID device, UInt64 action, void *info) {
    return noErr;
}

static Boolean has_property(AudioServerPlugInDriverRef driver, AudioObjectID object, pid_t client, const AudioObjectPropertyAddress *address) {
    return has(object, address);
}

static OSStatus is_settable(AudioServerPlugInDriverRef driver, AudioObjectID object, pid_t client,
    const AudioObjectPropertyAddress *address, Boolean *out) {
    if (!has(object, address)) {
        return kAudioHardwareUnknownPropertyError;
    }
    *out = false;
    return noErr;
}

static OSStatus data_size(AudioServerPlugInDriverRef driver, AudioObjectID object, pid_t client,
    const AudioObjectPropertyAddress *address, UInt32 qualifier_size, const void *qualifier, UInt32 *out) {
    if (!has(object, address)) {
        return kAudioHardwareUnknownPropertyError;
    }
    *out = size_of(object, address);
    return noErr;
}

static OSStatus data(AudioServerPlugInDriverRef driver, AudioObjectID object, pid_t client,
    const AudioObjectPropertyAddress *address, UInt32 qualifier_size, const void *qualifier, UInt32 room,
    UInt32 *size, void *out) {
    if (!has(object, address)) {
        return kAudioHardwareUnknownPropertyError;
    }
    return get(object, address, qualifier_size, qualifier, room, size, out);
}

static OSStatus set_data(AudioServerPlugInDriverRef driver, AudioObjectID object, pid_t client,
    const AudioObjectPropertyAddress *address, UInt32 qualifier_size, const void *qualifier, UInt32 size, const void *value) {
    return has(object, address) ? kAudioHardwareIllegalOperationError : kAudioHardwareUnknownPropertyError;
}

static OSStatus start_io(AudioServerPlugInDriverRef driver, AudioObjectID device, UInt32 client) {
    pthread_mutex_lock(&lock);
    if (running++ == 0) {
        anchor = mach_absolute_time();
        periods = 0;
        memset(ring, 0, sizeof(ring));
    }
    pthread_mutex_unlock(&lock);
    return noErr;
}

static OSStatus stop_io(AudioServerPlugInDriverRef driver, AudioObjectID device, UInt32 client) {
    pthread_mutex_lock(&lock);
    if (running > 0) {
        running--;
    }
    pthread_mutex_unlock(&lock);
    return noErr;
}

// The clock: a time stamp each PERIOD frames of the host's time since I/O started.
static OSStatus zero_time_stamp(AudioServerPlugInDriverRef driver, AudioObjectID device, UInt32 client,
    Float64 *sample_time, UInt64 *host_time, UInt64 *seed) {
    pthread_mutex_lock(&lock);
    Float64 ticks_per_period = ticks_per_frame * PERIOD;
    UInt64 now = mach_absolute_time();
    while (anchor + (UInt64)((Float64)(periods + 1) * ticks_per_period) <= now) {
        periods++;
    }
    *sample_time = (Float64)periods * PERIOD;
    *host_time = anchor + (UInt64)((Float64)periods * ticks_per_period);
    *seed = 1;
    pthread_mutex_unlock(&lock);
    return noErr;
}

static OSStatus will_do(AudioServerPlugInDriverRef driver, AudioObjectID device, UInt32 client, UInt32 operation,
    Boolean *will, Boolean *in_place) {
    *will = operation == kAudioServerPlugInIOOperationReadInput || operation == kAudioServerPlugInIOOperationWriteMix;
    *in_place = true;
    return noErr;
}

static OSStatus begin_or_end(AudioServerPlugInDriverRef driver, AudioObjectID device, UInt32 client,
    UInt32 operation, UInt32 frames, const AudioServerPlugInIOCycleInfo *cycle) {
    return noErr;
}

// On the device's I/O thread, which runs every operation of a cycle in turn: the mix
// into the ring at its sample time, and the input out of it at its own, left silent.
static OSStatus do_io(AudioServerPlugInDriverRef driver, AudioObjectID device, AudioObjectID stream, UInt32 client,
    UInt32 operation, UInt32 frames, const AudioServerPlugInIOCycleInfo *cycle, void *main, void *secondary) {
    float *buffer = main;
    if (operation == kAudioServerPlugInIOOperationWriteMix && stream == OUTPUT) {
        UInt64 at = (UInt64)cycle->mOutputTime.mSampleTime;
        for (UInt32 f = 0; f < frames; f++) {
            UInt64 slot = (at + f) % RING_FRAMES;
            memcpy(&ring[slot * CHANNELS], &buffer[f * CHANNELS], CHANNELS * sizeof(float));
        }
    }
    if (operation == kAudioServerPlugInIOOperationReadInput && stream == INPUT) {
        UInt64 at = (UInt64)cycle->mInputTime.mSampleTime;
        for (UInt32 f = 0; f < frames; f++) {
            UInt64 slot = (at + f) % RING_FRAMES;
            memcpy(&buffer[f * CHANNELS], &ring[slot * CHANNELS], CHANNELS * sizeof(float));
            memset(&ring[slot * CHANNELS], 0, CHANNELS * sizeof(float));
        }
    }
    return noErr;
}

static AudioServerPlugInDriverInterface interface = {
    NULL,
    query_interface,
    add_ref,
    release,
    initialize,
    create_device,
    destroy_device,
    client_change,
    client_change,
    configuration,
    configuration,
    has_property,
    is_settable,
    data_size,
    data,
    set_data,
    start_io,
    stop_io,
    zero_time_stamp,
    will_do,
    begin_or_end,
    do_io,
    begin_or_end,
};
static AudioServerPlugInDriverInterface *interface_pointer = &interface;
static AudioServerPlugInDriverRef driver_ref = &interface_pointer;

static HRESULT query_interface(void *driver, REFIID uuid, LPVOID *out) {
    CFUUIDRef asked = CFUUIDCreateFromUUIDBytes(NULL, uuid);
    HRESULT answer = E_NOINTERFACE;
    if (CFEqual(asked, IUnknownUUID) || CFEqual(asked, kAudioServerPlugInDriverInterfaceUUID)) {
        add_ref(driver);
        *out = driver_ref;
        answer = S_OK;
    }
    CFRelease(asked);
    return answer;
}

static ULONG add_ref(void *driver) {
    return atomic_fetch_add(&references, 1) + 1;
}

static ULONG release(void *driver) {
    UInt32 left = atomic_load(&references);
    if (left > 0) {
        left = atomic_fetch_sub(&references, 1) - 1;
    }
    return left;
}

// The factory `Info.plist` names: the one driver, for the Audio Server plug-in type.
__attribute__((visibility("default"))) void *ShuyiLoopbackCreate(CFAllocatorRef allocator, CFUUIDRef type) {
    return CFEqual(type, kAudioServerPlugInTypeUUID) ? driver_ref : NULL;
}
