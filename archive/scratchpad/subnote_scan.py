"""Per 4 s window: beat-tracked at ~200/min on the phone model, the median level of each beat's hit vs the strongest
hit between beats (dB), and the beat-to-beat level spread. usage: subnote_scan.py file..."""
import sys, numpy as np, librosa
sys.path.insert(0, '/home/amipo/workspace/Glass-of-water/cpr')
from phone_check import phone
for f in sys.argv[1:]:
    y, _ = librosa.load(f, sr=44100); x = librosa.resample(phone(y, 44100), orig_sr=44100, target_sr=22050)
    env = librosa.onset.onset_strength(y=x, sr=22050, hop_length=64); fps = 22050 / 64
    _, b = librosa.beat.beat_track(onset_envelope=env, sr=22050, hop_length=64, start_bpm=200, tightness=400)
    bt = b / fps
    # amplitude envelope at 1 kHz
    a = np.abs(librosa.resample(x, orig_sr=22050, target_sr=1000))
    rows = []
    for w0 in range(0, int(len(y) / 44100) - 4, 2):
        bb = bt[(bt >= w0) & (bt < w0 + 4)]
        if len(bb) < 8: continue
        rate = 60 / np.median(np.diff(bb))
        on = np.array([env[max(0, int(t * fps) - 3):int(t * fps) + 6].max() for t in bb[:-1]]) + 1e-6
        mid = np.array([env[int((t + 0.06) * fps):int((n - 0.04) * fps)].max() for t, n in zip(bb[:-1], bb[1:])]) + 1e-6
        rows.append((w0, rate, 20 * np.log10(np.median(on) / np.median(mid)), 20 * np.log10(on.max() / on.min())))
    good = [r for r in rows if abs(r[1] - 200) < 4 and r[2] > 8]
    print(f.split('/')[-1], 'windows ok (rate 196-204, beat over in-between > 8 dB):', [(r[0], round(r[1]), round(r[2], 1), round(r[3], 1)) for r in good][:20])
