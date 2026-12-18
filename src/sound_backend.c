#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

#ifdef HAVE_PULSEAUDIO
#include <pulse/pulseaudio.h>

#define MAX_VOICES 16
#define TARGET_LATENCY_MS 20
#define IDLE_CORK_SECONDS 3
#define MAX_PACKS 2
#define MAX_SAMPLES_PER_PACK 16

typedef struct {
    int16_t *pcm;
    size_t sample_count;
} PreloadedSample;

typedef struct {
    const char *name;
    int sample_count;
    PreloadedSample samples[MAX_SAMPLES_PER_PACK];
} SoundPack;

typedef struct {
    const int16_t *pcm;
    size_t total_samples;
    size_t pos;
    float volume;
    int active;
} Voice;

static SoundPack g_packs[MAX_PACKS] = {
    { "nk_creams", 0, {{0}} },
    { "akko_lavenders", 0, {{0}} },
};

static Voice g_voices[MAX_VOICES];
static pa_threaded_mainloop *g_mainloop = NULL;
static pa_context *g_ctx = NULL;
static pa_stream *g_stream = NULL;
static int g_stream_corked = 1;
static uint64_t g_idle_silence_frames = 0;
static uint64_t g_rng_state = 0x9E3779B97F4A7C15ULL;

static int next_rand(int bound) {
    if (bound <= 1) return 0;
    uint64_t z = (g_rng_state += 0x9E3779B97F4A7C15ULL);
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    z = z ^ (z >> 31);
    return (int)(z % (uint64_t)bound);
}

static int parse_wav_into(const uint8_t *data, size_t total_size, PreloadedSample *out) {
    if (!data || total_size < 44 || memcmp(data, "RIFF", 4) != 0 || memcmp(data + 8, "WAVE", 4) != 0) {
        return 0;
    }

    size_t offset = 12;
    int found_fmt = 0;
    int found_data = 0;
    int audio_format = 1;
    int channels = 2;
    int rate = 44100;
    int bits_per_sample = 16;
    const uint8_t *pcm_ptr = NULL;
    size_t pcm_size = 0;

    while (offset + 8 <= total_size) {
        const char *chunk_id = (const char *)(data + offset);
        uint32_t chunk_size =
            (uint32_t)data[offset + 4] |
            ((uint32_t)data[offset + 5] << 8) |
            ((uint32_t)data[offset + 6] << 16) |
            ((uint32_t)data[offset + 7] << 24);
        offset += 8;

        if (memcmp(chunk_id, "fmt ", 4) == 0 && chunk_size >= 16 && offset + chunk_size <= total_size) {
            audio_format = (int)(data[offset] | (data[offset + 1] << 8));
            channels = (int)(data[offset + 2] | (data[offset + 3] << 8));
            rate = (int)(
                (uint32_t)data[offset + 4] |
                ((uint32_t)data[offset + 5] << 8) |
                ((uint32_t)data[offset + 6] << 16) |
                ((uint32_t)data[offset + 7] << 24)
            );
            bits_per_sample = (int)(data[offset + 14] | (data[offset + 15] << 8));
            found_fmt = 1;
        } else if (memcmp(chunk_id, "data", 4) == 0) {
            if (offset + chunk_size > total_size) {
                chunk_size = (uint32_t)(total_size - offset);
            }
            pcm_ptr = data + offset;
            pcm_size = chunk_size;
            found_data = 1;
            break;
        }

        offset += chunk_size;
        if (chunk_size % 2 != 0) offset++;
    }

    if (!found_fmt || !found_data || pcm_size == 0) return 0;
    if (audio_format != 1 || bits_per_sample != 16 || (channels != 1 && channels != 2) || rate != 44100) {
        return 0;
    }

    if (channels == 1) {
        size_t mono_samples = pcm_size / sizeof(int16_t);
        int16_t *buf = (int16_t *)malloc(mono_samples * 2 * sizeof(int16_t));
        if (!buf) return 0;
        for (size_t i = 0; i < mono_samples; i++) {
            int16_t sample;
            memcpy(&sample, pcm_ptr + i * 2, sizeof(int16_t));
            buf[i * 2] = sample;
            buf[i * 2 + 1] = sample;
        }
        out->pcm = buf;
        out->sample_count = mono_samples * 2;
    } else {
        size_t count = pcm_size / sizeof(int16_t);
        int16_t *buf = (int16_t *)malloc(count * sizeof(int16_t));
        if (!buf) return 0;
        memcpy(buf, pcm_ptr, count * sizeof(int16_t));
        out->pcm = buf;
        out->sample_count = count;
    }
    return 1;
}

static SoundPack *find_pack(const char *pack_name) {
    if (!pack_name) return &g_packs[0];
    for (int i = 0; i < MAX_PACKS; i++) {
        if (strcmp(g_packs[i].name, pack_name) == 0) {
            return &g_packs[i];
        }
    }
    return &g_packs[0];
}

static void stream_write_cb(pa_stream *s, size_t nbytes, void *userdata) {
    (void)userdata;
    if (nbytes == 0) return;

    size_t num_frames = nbytes / 4;
    if (num_frames == 0) return;
    size_t bytes_to_write = num_frames * 4;

    void *dest = NULL;
    size_t writable = bytes_to_write;
    int using_begin_write = 0;
    if (pa_stream_begin_write(s, &dest, &writable) == 0 && dest != NULL) {
        using_begin_write = 1;
        num_frames = writable / 4;
        bytes_to_write = num_frames * 4;
    } else {
        dest = calloc(1, bytes_to_write);
        if (!dest) return;
    }

    int16_t *out = (int16_t *)dest;
    int any_active = 0;
    for (int v = 0; v < MAX_VOICES; v++) {
        if (g_voices[v].active) {
            any_active = 1;
            break;
        }
    }

    if (!any_active) {
        memset(dest, 0, bytes_to_write);
        g_idle_silence_frames += num_frames;
        if (!g_stream_corked && g_idle_silence_frames > (44100ULL * IDLE_CORK_SECONDS)) {
            g_stream_corked = 1;
            pa_stream_cork(s, 1, NULL, NULL);
        }
    } else {
        g_idle_silence_frames = 0;
        for (size_t f = 0; f < num_frames; f++) {
            int32_t mix_l = 0;
            int32_t mix_r = 0;
            for (int v = 0; v < MAX_VOICES; v++) {
                Voice *voice = &g_voices[v];
                if (!voice->active) continue;
                if (voice->pos + 1 < voice->total_samples) {
                    mix_l += (int32_t)(voice->pcm[voice->pos] * voice->volume);
                    mix_r += (int32_t)(voice->pcm[voice->pos + 1] * voice->volume);
                    voice->pos += 2;
                } else {
                    voice->active = 0;
                }
            }
            if (mix_l > 32767) mix_l = 32767;
            else if (mix_l < -32768) mix_l = -32768;
            if (mix_r > 32767) mix_r = 32767;
            else if (mix_r < -32768) mix_r = -32768;
            out[f * 2] = (int16_t)mix_l;
            out[f * 2 + 1] = (int16_t)mix_r;
        }
    }

    if (using_begin_write) {
        pa_stream_write(s, dest, bytes_to_write, NULL, 0, PA_SEEK_RELATIVE);
    } else {
        pa_stream_write(s, dest, bytes_to_write, free, 0, PA_SEEK_RELATIVE);
    }
}

static void stream_state_cb(pa_stream *s, void *userdata) {
    (void)userdata;
    if (pa_stream_get_state(s) == PA_STREAM_READY) {
        g_stream_corked = 1;
    }
}

static void create_stream(void) {
    if (g_stream != NULL || g_ctx == NULL) return;

    pa_sample_spec ss;
    ss.format = PA_SAMPLE_S16LE;
    ss.rate = 44100;
    ss.channels = 2;

    pa_proplist *proplist = pa_proplist_new();
    pa_proplist_sets(proplist, PA_PROP_APPLICATION_NAME, "Pace");
    pa_proplist_sets(proplist, PA_PROP_APPLICATION_ID, "dev.fahadshahbaz.pace");
    pa_proplist_sets(proplist, PA_PROP_MEDIA_ROLE, "event");
    pa_proplist_sets(proplist, PA_PROP_MEDIA_NAME, "Typing Sound");

    g_stream = pa_stream_new_with_proplist(g_ctx, "Keypress Sound", &ss, NULL, proplist);
    pa_proplist_free(proplist);
    if (!g_stream) return;

    pa_stream_set_state_callback(g_stream, stream_state_cb, NULL);
    pa_stream_set_write_callback(g_stream, stream_write_cb, NULL);

    pa_buffer_attr attr;
    attr.maxlength = (uint32_t)-1;
    attr.tlength = (uint32_t)pa_usec_to_bytes(TARGET_LATENCY_MS * PA_USEC_PER_MSEC, &ss);
    attr.prebuf = (uint32_t)-1;
    attr.minreq = (uint32_t)pa_usec_to_bytes(5 * PA_USEC_PER_MSEC, &ss);
    attr.fragsize = (uint32_t)-1;

    pa_stream_flags_t flags =
        (pa_stream_flags_t)(PA_STREAM_ADJUST_LATENCY | PA_STREAM_AUTO_TIMING_UPDATE | PA_STREAM_START_CORKED);
    if (pa_stream_connect_playback(g_stream, NULL, &attr, flags, NULL, NULL) < 0) {
        pa_stream_unref(g_stream);
        g_stream = NULL;
    }
}

static void context_state_cb(pa_context *c, void *userdata) {
    (void)userdata;
    pa_context_state_t state = pa_context_get_state(c);
    if (state == PA_CONTEXT_READY) {
        create_stream();
    } else if (!PA_CONTEXT_IS_GOOD(state)) {
        if (g_stream) {
            pa_stream_disconnect(g_stream);
            pa_stream_unref(g_stream);
            g_stream = NULL;
        }
    }
}

void pace_sound_register_wav(const char *pack_name, const uint8_t *wav_bytes, size_t len) {
    if (!pack_name || !wav_bytes || len == 0) return;
    if (g_mainloop) pa_threaded_mainloop_lock(g_mainloop);
    SoundPack *pack = find_pack(pack_name);
    if (pack->sample_count < MAX_SAMPLES_PER_PACK) {
        PreloadedSample s = {0};
        if (parse_wav_into(wav_bytes, len, &s)) {
            pack->samples[pack->sample_count++] = s;
        }
    }
    if (g_mainloop) pa_threaded_mainloop_unlock(g_mainloop);
}

void pace_sound_backend_init(void) {
    if (g_mainloop != NULL) return;

    g_mainloop = pa_threaded_mainloop_new();
    if (!g_mainloop) return;

    pa_threaded_mainloop_lock(g_mainloop);
    g_ctx = pa_context_new(pa_threaded_mainloop_get_api(g_mainloop), "Pace");
    if (!g_ctx) {
        pa_threaded_mainloop_unlock(g_mainloop);
        pa_threaded_mainloop_free(g_mainloop);
        g_mainloop = NULL;
        return;
    }

    pa_context_set_state_callback(g_ctx, context_state_cb, NULL);
    if (pa_context_connect(g_ctx, NULL, PA_CONTEXT_NOFAIL, NULL) < 0) {
        pa_context_unref(g_ctx);
        g_ctx = NULL;
        pa_threaded_mainloop_unlock(g_mainloop);
        pa_threaded_mainloop_free(g_mainloop);
        g_mainloop = NULL;
        return;
    }

    if (pa_threaded_mainloop_start(g_mainloop) < 0) {
        pa_context_disconnect(g_ctx);
        pa_context_unref(g_ctx);
        g_ctx = NULL;
        pa_threaded_mainloop_unlock(g_mainloop);
        pa_threaded_mainloop_free(g_mainloop);
        g_mainloop = NULL;
        return;
    }
    pa_threaded_mainloop_unlock(g_mainloop);
}

void pace_sound_backend_cleanup(void) {
    if (!g_mainloop) return;

    pa_threaded_mainloop_stop(g_mainloop);
    if (g_stream) {
        pa_stream_disconnect(g_stream);
        pa_stream_unref(g_stream);
        g_stream = NULL;
    }
    if (g_ctx) {
        pa_context_disconnect(g_ctx);
        pa_context_unref(g_ctx);
        g_ctx = NULL;
    }
    pa_threaded_mainloop_free(g_mainloop);
    g_mainloop = NULL;

    for (int v = 0; v < MAX_VOICES; v++) {
        g_voices[v].active = 0;
        g_voices[v].pcm = NULL;
    }
    g_idle_silence_frames = 0;
    g_stream_corked = 1;
}

void pace_sound_backend_play_click(const char *pack_name, double volume) {
    if (!g_mainloop || volume <= 0.001) return;
    if (volume > 1.0) volume = 1.0;

    pa_threaded_mainloop_lock(g_mainloop);
    if (!g_stream || pa_stream_get_state(g_stream) != PA_STREAM_READY) {
        pa_threaded_mainloop_unlock(g_mainloop);
        return;
    }

    SoundPack *pack = find_pack(pack_name);
    if (pack->sample_count <= 0) {
        pa_threaded_mainloop_unlock(g_mainloop);
        return;
    }

    int idx = next_rand(pack->sample_count);
    PreloadedSample *sample = &pack->samples[idx];
    if (!sample->pcm || sample->sample_count == 0) {
        pa_threaded_mainloop_unlock(g_mainloop);
        return;
    }

    int chosen = -1;
    size_t max_pos = 0;
    int oldest = 0;
    for (int v = 0; v < MAX_VOICES; v++) {
        if (!g_voices[v].active) {
            chosen = v;
            break;
        }
        if (g_voices[v].pos > max_pos) {
            max_pos = g_voices[v].pos;
            oldest = v;
        }
    }
    if (chosen == -1) chosen = oldest;

    g_voices[chosen].pcm = sample->pcm;
    g_voices[chosen].total_samples = sample->sample_count;
    g_voices[chosen].pos = 0;
    g_voices[chosen].volume = (float)volume;
    g_voices[chosen].active = 1;

    if (g_stream_corked) {
        g_stream_corked = 0;
        g_idle_silence_frames = 0;
        pa_stream_cork(g_stream, 0, NULL, NULL);
    }
    pa_threaded_mainloop_unlock(g_mainloop);
}

#else

void pace_sound_register_wav(const char *pack_name, const uint8_t *wav_bytes, size_t len) {
    (void)pack_name;
    (void)wav_bytes;
    (void)len;
}
void pace_sound_backend_init(void) {}
void pace_sound_backend_cleanup(void) {}
void pace_sound_backend_play_click(const char *pack_name, double volume) {
    (void)pack_name;
    (void)volume;
}

#endif
