"""Builds the CPR reel's audio: song sections, the narration, and the push times. Writes out/mix.wav and out/timeline.json.
Songs come from Demucs stems (stems/htdemucs/<song>/), so the drum bus can be shaped for phone speakers (master.py)
and ducked less than the rest of the music under the narration."""
import json, subprocess, numpy as np, librosa, os, pyloudnorm
from scipy.signal import butter, sosfilt
import master
D = os.path.dirname(os.path.abspath(__file__)); SR = 48000
ST = os.path.join(D, 'stems', 'htdemucs')
SONGS = {  # stem folder, stem time zero in the original song (s), section start in the original (s), known tempo,
           # pulse ('beat', or 'kick' = every bass-drum hit), tracking window (s), music before the first line (s), drum processing
    # the "Ah, ha, ha, ha, stayin' alive" hook starts at 91.8 s and plays clear before the narration
    'stayin': ('stayin', 0, 91.5, 103, 'beat', 30, 4.8, {}),
    'ttfaf': ('ttfaf', 0, 33.0, 200, 'beat', 30, 1.5, {}),
    # Trivium, In Waves: 331-348 s, 98% of kick intervals within 12% of the median
    'inwaves': ('inwaves', 0, 331.0, 306, 'kick', 20, 1.5, dict(harm_db=-3, click_db=6)),
    # the drum intro: double bass alone, before the guitars
    'painkiller': ('painkiller', 0, 8.0, 413, 'kick', 20, 1.5, dict(click_db=6, harm_db=-3)),
    'bright': ('bright', 0, 158.0, 148, 'beat', 30, 1.5, {}),   # every beat has a drum hit (pulse_cover.py)
    'rockyou': ('rockyou', 0, 57.4, 81, 'beat', 30, 1.5, dict(harm_db=-3)),   # stomp, stomp, clap: a hit on every beat
    'loveyou': ('loveyoutodeath', 0, 241.6, 56, 'beat', 14, 1.5, dict(harm_db=-3)),   # Type O Negative: a hit on every beat, none between
    'ahab': ('ahab', 480, 616.1, 32, 'beat', 24, 1.5, dict(harm_db=-3)),   # a hit on every beat at 32
}
# segment: name, song, narration lines, the song continues from the previous segment. One push per pulse, never doubled or halved.
SEGS = [
    ('human', 'stayin', ['l01', 'l02'], False),
    ('catdog', 'stayin', ['l03'], True),
    ('rat', 'ttfaf', ['l04'], False),
    ('mouse', 'inwaves', ['l05'], False),
    ('curve', 'inwaves', ['l06'], True),
    ('shrew', 'painkiller', ['l07'], False),
    ('rabbit', 'bright', ['l08'], False),
    ('horse', 'rockyou', ['l09'], False),
    ('elephant', 'loveyou', ['l10'], False),
    ('whale', 'ahab', ['l11', 'l12'], False),
]
GAP, TAIL = 0.35, 2.2   # between lines, after the last line
VOICE_AF = ('highpass=f=90,equalizer=f=4500:t=q:w=1.2:g=-4,equalizer=f=8000:t=q:w=1.0:g=-5,highshelf=f=10000:g=-4,'
            'deesser=i=0.6:m=0.5:f=0.5,acompressor=threshold=-24dB:ratio=4:attack=4:release=90:knee=4:makeup=3,'
            'alimiter=limit=0.7:level=false,loudnorm=I=-16:TP=-2:LRA=5')

def load(path, af=None, t0=0.0, dur=None):
    cmd = ['ffmpeg', '-v', 'error', '-ss', str(t0)] + (['-t', str(dur)] if dur else []) + ['-i', path]
    if af: cmd += ['-af', af]
    cmd += ['-ac', '1', '-ar', str(SR), '-f', 'f32le', '-']
    return np.frombuffer(subprocess.run(cmd, capture_output=True, check=True).stdout, np.float32).copy()

def drum_mono(song, a, dur, af=None):
    stem, z = SONGS[song][:2]
    return load(os.path.join(ST, stem, 'drums.wav'), af, a - z, dur)

beats_cache = {}
def beats(song):
    """Pulse times, in seconds after the section start, tracked on the drum stem."""
    if song not in beats_cache:
        _, _, off, bpm, pulse, win = SONGS[song][:6]
        sr = 22050
        if pulse == 'kick':
            y = librosa.resample(drum_mono(song, off, win, 'highpass=f=35,lowpass=f=140'), orig_sr=SR, target_sr=sr, res_type='polyphase')
            env = librosa.onset.onset_strength(y=y, sr=sr, hop_length=64, n_mels=16, fmax=200)
            y2 = librosa.resample(drum_mono(song, off, win, 'highpass=f=40,lowpass=f=120'), orig_sr=SR, target_sr=sr, res_type='polyphase')
            e2 = librosa.onset.onset_strength(y=y2, sr=sr, hop_length=32, n_mels=8, fmax=160)
            P = 60 / bpm
            pk = librosa.util.peak_pick(e2, pre_max=15, post_max=15, pre_avg=50, post_avg=50, delta=e2.std() * 0.5, wait=int(sr / 32 * P * 0.6))
            on = list(pk * 32 / sr)
            # the pushes are the real kicks; a gap of more than 1.5 periods (a fill or a missed hit) is filled evenly
            bt = [on[0]]
            for x in on[1:]:
                gap = x - bt[-1]; k = int(round(gap / P))
                if k >= 2 and gap > 1.5 * P: bt += [bt[-1] + gap * j / k for j in range(1, k)]
                bt.append(x)
            bt = np.array(bt)
            print(f'{song}: {len(on)} real kicks, {len(bt) - len(on)} filled')
        else:
            # track over the whole drum stem (a long context fixes the beat phase), keep the beats in the section
            stem, z = SONGS[song][:2]
            y = librosa.resample(load(os.path.join(ST, stem, 'drums.wav')), orig_sr=SR, target_sr=sr, res_type='polyphase')
            env = librosa.onset.onset_strength(y=y, sr=sr, hop_length=128)
            _, b = librosa.beat.beat_track(onset_envelope=env, sr=sr, hop_length=128, start_bpm=bpm, tightness=200)
            bt = b * 128 / sr + z - off
            bt = bt[(bt >= -0.05) & (bt <= win)]
        med = 60 / np.median(np.diff(bt))
        if abs(med - bpm) > 0.06 * bpm: raise SystemExit(f'{song}: tracked {med:.1f} per minute, expected {bpm}')
        beats_cache[song] = bt
        print(f'{song}: {med:.1f} per minute over {len(bt)} pulses ({pulse}), last at {bt[-1]:.1f} s')
    return beats_cache[song]

voice_len = {l: len(load(os.path.join(D, 'voice', l + '.mp3'))) / SR for s in SEGS for l in s[2]}
t, segs, song_t0 = 0.0, [], {}
for name, song, lines, cont in SEGS:
    bt = beats(song)
    if not cont:
        song_t0[song] = t - bt[0]           # the section's first pulse lands on the segment start
        lt = t + SONGS[song][6]
    else:
        lt = t + 0.2
    lines_at = []
    for l in lines: lines_at.append((l, lt)); lt += voice_len[l] + GAP
    t1 = lt - GAP + TAIL
    if t1 - song_t0[song] > bt[-1] + 0.5: print(f'WARNING {name}: segment runs past the tracked pulses of {song}')
    b = song_t0[song] + bt   # one push per pulse
    pushes = [float(x) for x in b if t <= x < t1]
    segs.append(dict(name=name, song=song, song_shift=float(SONGS[song][2] - SONGS[song][1] - song_t0[song]), t0=t, t1=t1, pulse=SONGS[song][4], lines=lines_at, pushes=pushes,
                     bpm=float(60 / np.median(np.diff(bt)))))
    t = t1
T = t + 0.5
N = int(T * SR)
meter = pyloudnorm.Meter(SR)
drums = np.zeros((2, N), np.float32); bed = np.zeros((2, N), np.float32); voice = np.zeros(N, np.float32)
DRUM_UP = 10 ** (2.5 / 20)   # drum bus level over the bed
# each song plays over its segments with 0.3 s fades, each section at -16 LUFS
spans = {}
for s in segs: spans.setdefault(s['song'], [s['t0'], s['t1']]); spans[s['song']][1] = s['t1']
for song, (a, b) in spans.items():
    stem, z, off = SONGS[song][:3]; kw = SONGS[song][7]; t0 = song_t0[song]
    dr, bd = master.process(stem, off + (a - t0) - z, b - a + 0.3, SR, **kw); dr *= DRUM_UP
    gain = 10 ** ((-16 - meter.integrated_loudness((dr + bd).T)) / 20)
    fade = int(0.3 * SR); env = np.ones(dr.shape[1], np.float32); env[:fade] = np.linspace(0, 1, fade); env[-fade:] = np.linspace(1, 0, fade)
    i = int(a * SR); n = min(dr.shape[1], N - i)
    drums[:, i:i + n] += (dr * env * gain)[:, :n]; bed[:, i:i + n] += (bd * env * gain)[:, :n]
for s in segs:
    for l, lt in s['lines']:
        x = load(os.path.join(D, 'voice', l + '.mp3'), VOICE_AF); i = int(lt * SR); voice[i:i + len(x)] += x[:N - i]
# under the narration the bed ducks to -12 dB but the drums only to -6 dB, so the pulse stays audible
def movavg(x, k):
    c = np.cumsum(np.pad(x.astype(np.float64), (k // 2, k - k // 2), mode='edge')); return ((c[k:] - c[:-k]) / k)[:len(x)]
act = movavg((np.abs(voice) > 0.01).astype(np.float32), int(0.1 * SR)) > 0
duck = lambda db: movavg(np.where(act, 10 ** (db / 20), 1.0), int(0.25 * SR)).astype(np.float32)
music = drums * duck(-6) + bed * duck(-12)
# music bus: rumble high-pass, then a gentle glue compressor (2:1, 10 ms attack, 150 ms release, 6 dB soft knee)
music = sosfilt(butter(2, 30, 'high', fs=SR, output='sos'), music, axis=1)
lvl = 20 * np.log10(master.follower(music.mean(0), SR, 0.010, 0.150) + 1e-9)
thr = np.percentile(lvl[lvl > -60], 80) - 2; knee = 6
over = lvl - thr
gr = np.where(over > knee / 2, over / 2, np.where(over > -knee / 2, (over + knee / 2) ** 2 / (4 * knee), 0))
music = music * 10 ** (-gr / 20)
mix = music * 0.8 + voice[None, :]
# master: -14 LUFS, then a look-ahead limiter at -1 dBFS
mix = mix * 10 ** ((-14 - meter.integrated_loudness(mix.T)) / 20)
mix = np.ascontiguousarray(mix.T.astype(np.float32))
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(SR), '-ac', '2', '-i', '-',
                '-af', 'alimiter=limit=0.89:attack=1:release=60:level=false', '-c:a', 'pcm_s24le', os.path.join(D, 'out', 'mix.wav')],
               input=mix.tobytes(), check=True)
print('glue compressor: median gain reduction when active', round(float(np.median(gr[gr > 0.1])), 1) if (gr > 0.1).any() else 0, 'dB')
json.dump(dict(T=T, segs=segs), open(os.path.join(D, 'out', 'timeline.json'), 'w'), indent=1)
for s in segs: print(f"{s['name']:9s} {s['t0']:6.2f}-{s['t1']:6.2f} {s['song']:10s} {s['bpm']:.1f} /min {s['pulse']} pushes {len(s['pushes'])} = {60*(len(s['pushes'])-1)/(s['pushes'][-1]-s['pushes'][0]):.0f}/min")
print('total', round(T, 1), 's')
