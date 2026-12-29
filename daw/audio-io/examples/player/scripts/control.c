// Control for the measurement: the smallest C render callback, on the same device and buffer
// size as rtaudio. Run beside it, it tells a slow machine from a slow callback: gaps and
// overloads that show up here too are not caused by the Blood code.
// Usage: control SECONDS. Plays silence.
#include <AudioToolbox/AudioToolbox.h>
#include <CoreAudio/CoreAudio.h>
#include <mach/mach_time.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static _Atomic uint64_t callbacks, gaps, lost_frames, overloads, worst_late;
static double next_sample = -1;

static OSStatus render(void *ref, AudioUnitRenderActionFlags *flags, const AudioTimeStamp *time,
                       UInt32 bus, UInt32 frames, AudioBufferList *data) {
    uint64_t now = mach_absolute_time();
    if (next_sample >= 0 && time->mSampleTime != next_sample) {
        atomic_fetch_add(&gaps, 1);
        if (time->mSampleTime > next_sample)
            atomic_fetch_add(&lost_frames, (uint64_t)(time->mSampleTime - next_sample));
    }
    next_sample = time->mSampleTime + frames;
    // Host time is when the block will be heard, so a callback past it has missed its slot.
    if (now > time->mHostTime && now - time->mHostTime > atomic_load(&worst_late))
        atomic_store(&worst_late, now - time->mHostTime);
    for (UInt32 i = 0; i < data->mNumberBuffers; i++)
        memset(data->mBuffers[i].mData, 0, data->mBuffers[i].mDataByteSize);
    atomic_fetch_add(&callbacks, 1);
    return noErr;
}

static OSStatus overloaded(AudioObjectID id, UInt32 n, const AudioObjectPropertyAddress *a, void *ref) {
    atomic_fetch_add(&overloads, 1);
    return noErr;
}

int main(int argc, char **argv) {
    unsigned seconds = argc > 1 ? (unsigned)atoi(argv[1]) : 5;
    AudioComponentDescription want = {kAudioUnitType_Output, kAudioUnitSubType_DefaultOutput,
                                      kAudioUnitManufacturer_Apple, 0, 0};
    AudioComponent found = AudioComponentFindNext(NULL, &want);
    AudioUnit unit;
    if (!found || AudioComponentInstanceNew(found, &unit)) return 1;
    AURenderCallbackStruct callback = {render, NULL};
    AudioUnitSetProperty(unit, kAudioUnitProperty_SetRenderCallback, kAudioUnitScope_Input, 0, &callback, sizeof callback);
    AudioObjectPropertyAddress address = {kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal, 0};
    AudioDeviceID device = 0;
    UInt32 size = sizeof device, frames = 64;
    AudioObjectGetPropertyData(kAudioObjectSystemObject, &address, 0, NULL, &size, &device);
    AudioUnitSetProperty(unit, kAudioDevicePropertyBufferFrameSize, kAudioUnitScope_Global, 0, &frames, sizeof frames);
    address.mSelector = kAudioDeviceProcessorOverload;
    AudioObjectAddPropertyListener(device, &address, overloaded, NULL);
    if (AudioUnitInitialize(unit) || AudioOutputUnitStart(unit)) return 1;
    sleep(seconds);
    AudioOutputUnitStop(unit);
    mach_timebase_info_data_t base;
    mach_timebase_info(&base);
    printf("control callbacks, gaps: %llu, %llu\n", callbacks, gaps);
    printf("control frames lost: %llu\n", lost_frames);
    printf("control HAL overload notices: %llu\n", overloads);
    printf("control latest start past its slot us: %.1f\n", worst_late * (double)base.numer / base.denom / 1000);
    return 0;
}
